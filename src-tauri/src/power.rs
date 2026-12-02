use crate::sync;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;
use windows::core::{PCWSTR, w};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    HPOWERNOTIFY, POWERBROADCAST_SETTING, RegisterPowerSettingNotification,
    UnregisterPowerSettingNotification,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG, PBT_APMRESUMEAUTOMATIC,
    PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE, RegisterClassExW,
    TranslateMessage, WINDOW_EX_STYLE, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_SETTINGCHANGE,
    WNDCLASSEXW, WS_OVERLAPPED, DEVICE_NOTIFY_WINDOW_HANDLE,
};

// GUID_CONSOLE_DISPLAY_STATE: 6fe69556-704a-47a0-8f24-c28d936fda47
const GUID_CONSOLE_DISPLAY_STATE: windows::core::GUID =
    windows::core::GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);

static ON_CHANGE_CALLBACK: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
static ON_APPEARANCE_CALLBACK: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
static ON_DISPLAY_CALLBACK: OnceLock<Box<dyn Fn(i32) + Send + Sync>> = OnceLock::new();
static SYNC_GENERATION: AtomicU64 = AtomicU64::new(0);
static SYNC_WORKER_RUNNING: AtomicBool = AtomicBool::new(false);
static SUSPENDED: AtomicBool = AtomicBool::new(false);

pub fn start_power_watcher<F, G, H>(on_sync_changed: F, on_appearance_changed: G, on_display_changed: H)
where
    F: Fn() + Send + Sync + 'static,
    G: Fn() + Send + Sync + 'static,
    H: Fn(i32) + Send + Sync + 'static,
{
    let _ = ON_CHANGE_CALLBACK.set(Box::new(on_sync_changed));
    let _ = ON_APPEARANCE_CALLBACK.set(Box::new(on_appearance_changed));
    let _ = ON_DISPLAY_CALLBACK.set(Box::new(on_display_changed));

    thread::spawn(|| unsafe {
        let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let class_name = w!("OpenRGBStudioPowerWatcher");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        // Must be an unshown top-level window (NOT HWND_MESSAGE) to receive WM_POWERBROADCAST.
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("OpenRGBStudioWatcher"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .unwrap_or_default();

        let notify: HPOWERNOTIFY = RegisterPowerSettingNotification(
            hwnd.into(),
            &GUID_CONSOLE_DISPLAY_STATE,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        )
        .unwrap_or_default();

        sync::log_info(&format!("PowerWatcher initialized, handle={:?}", notify.0));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if notify.0 != 0 {
            let _ = UnregisterPowerSettingNotification(notify);
        }
    });
}

fn notify_ui() {
    if let Some(cb) = ON_CHANGE_CALLBACK.get() {
        cb();
    }
}

fn run_reconciliation_loop<F>(generation: &AtomicU64, running: &AtomicBool, mut reconcile: F)
where
    F: FnMut(),
{
    loop {
        let observed = generation.load(Ordering::SeqCst);
        reconcile();
        running.store(false, Ordering::SeqCst);
        if generation.load(Ordering::SeqCst) != observed
            && running.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_ok()
        {
            continue;
        }
        break;
    }
}

// Keep one worker in flight. If Windows reports another transition while an
// SDK command is running, reconcile again using the latest display state.
pub fn request_reconcile() {
    SYNC_GENERATION.fetch_add(1, Ordering::SeqCst);
    if SYNC_WORKER_RUNNING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return;
    }
    thread::spawn(|| run_reconciliation_loop(&SYNC_GENERATION, &SYNC_WORKER_RUNNING, || {
        if sync::PAUSED.load(Ordering::SeqCst) { return; }
        let display = sync::LAST_DISPLAY_STATE.load(Ordering::SeqCst);
        // Startup restores after its short readiness delay. Do not report that
        // deliberate wait as an incomplete power-sync operation.
        if !SUSPENDED.load(Ordering::SeqCst) && matches!(display, 1 | 2) && sync::startup_restore_pending() && !sync::startup_restore_ready() { return; }
        let result = if SUSPENDED.load(Ordering::SeqCst) || display == 0 {
            Some(sync::turn_off_lights(false))
        } else if display == 1 || display == 2 {
            Some(if sync::startup_restore_pending() { sync::restore_pending_startup() } else { sync::restore_lights(false) })
        } else { None };
        if let Some(result) = result {
            match result {
                Ok(true) => {},
                Ok(false) => sync::log_info("Power sync was incomplete; saved state retained"),
                Err(error) => sync::log_info(&format!("Power sync failed: {error}")),
            }
            notify_ui();
        }
    }));
}

#[cfg(test)]
pub(crate) fn worker_running() -> bool {
    SYNC_WORKER_RUNNING.load(Ordering::SeqCst)
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_SETTINGCHANGE => {
            if let Some(callback) = ON_APPEARANCE_CALLBACK.get() { callback(); }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_POWERBROADCAST => {
            let wp = wparam.0 as u32;
            if wp == PBT_POWERSETTINGCHANGE && lparam.0 != 0 {
                let setting = &*(lparam.0 as *const POWERBROADCAST_SETTING);
                if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && setting.DataLength >= 4 {
                    let state = std::ptr::read_unaligned(setting.Data.as_ptr() as *const i32);
                    let prev = sync::LAST_DISPLAY_STATE.swap(state, Ordering::SeqCst);
                    if prev != state {
                        if let Some(callback) = ON_DISPLAY_CALLBACK.get() { callback(state); }
                    }
                    if prev == -1 {
                        sync::log_info(&format!("Initial DisplayState={state}"));
                        request_reconcile();
                    } else if prev != state {
                        sync::log_info(&format!("DisplayState changed: {prev} -> {state}"));
                        request_reconcile();
                    }
                }
            } else if wp == PBT_APMSUSPEND {
                sync::log_info("Event: PBT_APMSUSPEND");
                SUSPENDED.store(true, Ordering::SeqCst);
                request_reconcile();
            } else if wp == PBT_APMRESUMEAUTOMATIC || wp == PBT_APMRESUMESUSPEND {
                let ds = sync::LAST_DISPLAY_STATE.load(Ordering::SeqCst);
                sync::log_info(&format!("Event: PBT_APMRESUME, lastDisplayState={ds}"));
                SUSPENDED.store(false, Ordering::SeqCst);
                thread::spawn(|| {
                    thread::sleep(Duration::from_millis(2000));
                    request_reconcile();
                });
            }
            LRESULT(1)
        }
        WM_QUERYENDSESSION | WM_ENDSESSION => {
            if msg == WM_QUERYENDSESSION || wparam.0 != 0 {
                sync::log_info("Event: Windows SessionEnding");
                if !sync::PAUSED.load(Ordering::Relaxed) && !sync::read_turned_off_state() {
                    let _ = sync::save_current_snapshot();
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_transition_during_work_is_reconciled_again() {
        let generation = AtomicU64::new(1);
        let running = AtomicBool::new(true);
        let mut passes = 0;
        run_reconciliation_loop(&generation, &running, || {
            passes += 1;
            if passes == 1 { generation.fetch_add(1, Ordering::SeqCst); }
        });
        assert_eq!(passes, 2);
        assert!(!running.load(Ordering::SeqCst));
    }
}
