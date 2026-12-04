#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod color;
mod lighting;
mod commands;
mod openrgb;
mod power;
mod startup;
mod service;
mod driver;
mod sync;

use std::sync::atomic::Ordering;
use tauri::{
    AppHandle, Emitter, Listener, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    window::Color,
};
use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};

fn windows_light_mode(value_name: windows::core::PCWSTR) -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let mut value = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let result = unsafe {
        RegGetValueW(HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            value_name, RRF_RT_REG_DWORD, None,
            Some(&mut value as *mut u32 as *mut core::ffi::c_void), Some(&mut size))
    };
    result.0 == 0 && value != 0
}

fn tray_icon_bytes(light_taskbar: bool) -> &'static [u8] {
    if light_taskbar {
        include_bytes!("../icons/tray_on_light.png")
    } else {
        include_bytes!("../icons/tray_on.png")
    }
}

fn tray_icon_for_windows() -> tauri::Result<tauri::image::Image<'static>> {
    tauri::image::Image::from_bytes(tray_icon_bytes(windows_light_mode(windows::core::w!("SystemUsesLightTheme"))))
}

fn refresh_tray_appearance(app: &AppHandle) {
    if let (Some(tray), Ok(icon)) = (app.tray_by_id("main-tray"), tray_icon_for_windows()) {
        let _ = tray.set_icon(Some(icon));
    }
}

fn has_launch_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|argument| argument.trim().eq_ignore_ascii_case(flag))
}

fn launch_without_window(args: &[String]) -> bool {
    has_launch_flag(args, "--startup") || has_launch_flag(args, "--background")
}

fn restore_on_launch(args: &[String]) -> bool {
    has_launch_flag(args, "--startup") || !has_launch_flag(args, "--background")
}

fn obsolete_login_launch(args: &[String], service_ready: bool) -> bool {
    service_ready && has_launch_flag(args, "--startup")
}

#[cfg(test)]
mod appearance_tests {
    use super::*;

    #[test]
    fn packaged_frontend_contains_current_assets_without_mock_pages() {
        let context: tauri::Context<tauri::Wry> = tauri::generate_context!();
        let assets = context.assets();
        for path in ["index.html", "styles.css", "editor.css", "glass-optics.js", "select-menu.js", "assets/case-neutral.webp", "assets/scene-atlas.webp", "assets/fonts/LunivraUI-SC.woff2", "assets/fonts/OFL-NotoSansSC.txt", "assets/vendor/rdev-displacement.jpg", "assets/vendor/liquid-glass-react-MIT.txt", "assets/vendor/lucide-LICENSE.txt"] {
            assert!(assets.get(&path.into()).is_some(), "missing packaged asset: {path}");
        }
        let app = assets.get(&"app.js".into()).expect("packaged app.js");
        assert_eq!(app.as_ref(), include_bytes!("../../dist/app.js"), "packaged frontend is stale");
        for path in ["__mock.js", "__preview.html"] {
            assert!(assets.get(&path.into()).is_none(), "test-only asset was packaged: {path}");
        }
        #[cfg(not(dev))]
        assert!(!tauri::is_dev(), "production feature must not use Tauri development mode");
    }

    #[test]
    fn background_launch_does_not_imply_startup_restore() {
        let background = vec!["program.exe".into(), "--background".into()];
        assert!(launch_without_window(&background));
        assert!(!has_launch_flag(&background, "--startup"));
        assert!(launch_without_window(&["--startup".into()]));
        assert!(!launch_without_window(&["program.exe".into()]));
        assert!(restore_on_launch(&[]));
        assert!(restore_on_launch(&["--startup".into()]));
        assert!(!restore_on_launch(&background));
    }

    #[test]
    fn only_obsolete_login_launches_exit_when_the_service_is_ready() {
        assert!(obsolete_login_launch(&["--startup".into()], true));
        assert!(!obsolete_login_launch(&["--startup".into()], false));
        assert!(!obsolete_login_launch(&["--background".into()], true));
        assert!(!obsolete_login_launch(&[], true));
    }

    #[test]
    fn tray_assets_have_contrasting_silhouettes_for_both_taskbars() {
        let light = tauri::image::Image::from_bytes(tray_icon_bytes(true)).unwrap();
        let dark = tauri::image::Image::from_bytes(tray_icon_bytes(false)).unwrap();
        assert_eq!((light.width(), light.height()), (32, 32));
        assert_eq!((dark.width(), dark.height()), (32, 32));
        let count = |image: &tauri::image::Image<'_>, dark_ink: bool| image.rgba().chunks_exact(4).filter(|pixel| {
            let luminance = (2126 * u32::from(pixel[0]) + 7152 * u32::from(pixel[1]) + 722 * u32::from(pixel[2])) / 10_000;
            pixel[3] > 192 && if dark_ink { luminance < 100 } else { luminance > 200 }
        }).count();
        assert!(count(&light, true) > 150, "light taskbar needs a dark silhouette");
        assert!(count(&dark, false) > 150, "dark taskbar needs a light silhouette");
    }
}

fn attach_parent_console() {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(windows)]
fn set_app_user_model_id() {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let app_id = HSTRING::from("com.benniezhong.openrgb-studio");
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(&app_id);
    }
}

fn apply_round_corners(win: &tauri::WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
    };
    if let Ok(h) = win.hwnd() {
        let hwnd = HWND(h.0 as *mut core::ffi::c_void);
        let pref = DWMWCP_ROUND;
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &pref as *const _ as *const core::ffi::c_void,
                std::mem::size_of_val(&pref) as u32,
            );
        }
    }
}

thread_local! {
    // Controllers are destroyed on close. Reuse only the environment so each
    // reopen does not create another native environment in the tray process.
    static WEBVIEW_ENVIRONMENT: std::cell::RefCell<Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment>> = const { std::cell::RefCell::new(None) };
}

fn show_or_create_main_window(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || show_main_on_ui_thread(&handle));
}

fn show_main_on_ui_thread(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.set_zoom(1.0);
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }

    let prefs = sync::load_prefs_checked().unwrap_or_default();
    let dark = match prefs.appearance.as_str() {
        "dark" => true,
        "light" => false,
        _ => !windows_light_mode(windows::core::w!("AppsUseLightTheme")),
    };
    let background = if dark { Color(27, 29, 34, 255) } else { Color(236, 236, 239, 255) };
    let make_builder = || WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Lunivra")
        .inner_size(492.0, 744.0)
        // Fit small/high-DPI work areas; the main view scrolls when needed.
        .prevent_overflow()
        .decorations(false)
        .center()
        .resizable(false)
        .background_color(background);

    let environment = WEBVIEW_ENVIRONMENT.with(|slot| slot.borrow().clone());
    let had_cached_environment = environment.is_some();
    let builder = match environment {
        Some(environment) => make_builder().with_environment(environment),
        None => make_builder(),
    };
    let result = builder.build().or_else(|error| {
        if !had_cached_environment { return Err(error); }
        // A Runtime update or failed browser process may invalidate an environment.
        WEBVIEW_ENVIRONMENT.with(|slot| *slot.borrow_mut() = None);
        make_builder().build()
    });
    if let Ok(win) = result {
        let _ = win.with_webview(|webview| {
            WEBVIEW_ENVIRONMENT.with(|slot| *slot.borrow_mut() = Some(webview.environment()));
        });
        apply_round_corners(&win);
        // WebView2 persists page zoom across sessions; a stray Ctrl+wheel would
        // scale the fixed 492×744 layout, so pin it back to 1.0 on every open.
        let _ = win.set_zoom(1.0);
        let _ = win.set_focus();
    }
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "打开 Lunivra", true, None::<&str>)?;
    let off_item = MenuItem::with_id(app, "off", "立即关灯 (保存当前效果)", true, None::<&str>)?;
    let on_item = MenuItem::with_id(app, "on", "立即恢复开灯", true, None::<&str>)?;
    let pause_item = CheckMenuItem::with_id(
        app,
        "pause",
        "暂停随屏自动关灯",
        true,
        sync::PAUSED.load(Ordering::Relaxed),
        None::<&str>,
    )?;
    let restart_item = MenuItem::with_id(app, "restart-svc", "重启灯控服务（管理员）", true, None::<&str>)?;
    let log_item = MenuItem::with_id(app, "log", "查看运行日志", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &open_item,
            &PredefinedMenuItem::separator(app)?,
            &off_item,
            &on_item,
            &pause_item,
            &PredefinedMenuItem::separator(app)?,
            &restart_item,
            &log_item,
            &PredefinedMenuItem::separator(app)?,
            &quit_item,
        ],
    )?;

    let icon = tray_icon_for_windows()
        .unwrap_or_else(|_| app.default_window_icon().unwrap().clone());

    let pause_clone = pause_item.clone();
    let pause_from_window = pause_item.clone();
    app.listen("sync-pause-changed", move |_| {
        let _ = pause_from_window.set_checked(sync::PAUSED.load(Ordering::SeqCst));
    });
    let pause_from_service = pause_item.clone();
    app.listen("sync-changed", move |_| {
        if service::managed() {
            if let Ok(prefs) = sync::load_prefs_checked() {
                sync::PAUSED.store(prefs.sync_paused, Ordering::SeqCst);
                let _ = pause_from_service.set_checked(prefs.sync_paused);
            }
        }
    });
    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .tooltip("Lunivra · 随屏控灯运行中")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_or_create_main_window(tray.app_handle());
            }
        })
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "open" => show_or_create_main_window(app),
            "off" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    let _ = commands::turn_off_now();
                    let _ = handle.emit("sync-changed", ());
                });
            }
            "on" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    let _ = commands::restore_now();
                    let _ = handle.emit("sync-changed", ());
                });
            }
            "pause" => {
                let next = commands::get_studio_state().map(|s|!s.sync.paused).unwrap_or(!sync::PAUSED.load(Ordering::Relaxed));
                if let Err(error) = commands::toggle_sync_paused(app.clone(),next) {
                    let _ = pause_clone.set_checked(!next);
                    sync::log_info(&format!("Cannot save pause setting: {error}"));
                    let _ = app.emit("sync-error", error);
                    return;
                }
                let _ = pause_clone.set_checked(next);
                sync::log_info(&format!("Paused={next}"));
                if !next { power::request_reconcile(); }
                let _ = app.emit("sync-changed", ());
            }
            "restart-svc" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    if let Err(error) = commands::restart_lighting_service() {
                        show_or_create_main_window(&handle);
                        let _ = handle.emit("sync-error", error);
                    }
                    let _ = handle.emit("sync-changed", ());
                });
            }
            "log" => {
                let _ = commands::open_log_file();
            }
            "quit" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    if let Err(error) = lighting::flush() {
                        sync::log_info(&error);
                        show_or_create_main_window(&handle);
                        let _ = handle.emit("sync-error", error);
                        return;
                    }
                    handle.exit(0);
                });
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}

fn main() {
    let initial_args: Vec<String> = std::env::args().collect();
    if initial_args.get(1).is_some_and(|v|v=="--service") {
        if let Err(error)=service::run_dispatcher(){eprintln!("{error}");std::process::exit(1);}
        return;
    }
    if initial_args.get(1).is_some_and(|v|v=="--configure-service") {
        let result=if initial_args.len()==5 && ["enable","disable"].contains(&initial_args[2].as_str()) {
            service::configure_elevated(initial_args[2]=="enable",&initial_args[3],std::path::Path::new(&initial_args[4]))
        } else {Err("服务设置参数无效".into())};
        if let Err(error)=result {
            if let Some(directory)=initial_args.get(4){let _=std::fs::write(std::path::Path::new(directory).join("service-setup-error.txt"),error);}
            std::process::exit(1);
        }
        return;
    }
    #[cfg(windows)]
    set_app_user_model_id();

    color::seed_recent_snapshot();
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        let cmd = args[1].trim().to_ascii_lowercase();
        match cmd.as_str() {
            "--test-off" => {
                attach_parent_console();
                match commands::turn_off_now().map(|_| true) {
                    Ok(ok) => {
                        println!("TurnOffLights: {ok}");
                        std::process::exit(if ok { 0 } else { 1 });
                    }
                    Err(e) => {
                        eprintln!("TurnOffLights error: {e}");
                        std::process::exit(1);
                    }
                }
            }
            "--test-on" => {
                attach_parent_console();
                match commands::restore_now().map(|_| true) {
                    Ok(ok) => {
                        println!("RestoreLights: {ok}");
                        std::process::exit(if ok { 0 } else { 1 });
                    }
                    Err(e) => {
                        eprintln!("RestoreLights error: {e}");
                        std::process::exit(1);
                    }
                }
            }
            "--status" => {
                attach_parent_console();
                println!("{}", sync::query_status_text());
                std::process::exit(0);
            }
            _ => {}
        }
    }

    // Reconcile old installations on launch as well as on explicit service setup.
    // A legacy login command should not leave an unnecessary tray process behind.
    if service::managed() {
        let service_ready = service::get_service_state()
            .is_ok_and(|state| state.enabled && state.running && state.error.is_none());
        if service_ready {
            if let Err(error) = startup::retire_login_startup() {
                sync::log_info(&format!("Legacy login startup cleanup failed: {error}"));
            }
        }
        if obsolete_login_launch(&args, service_ready) {
            return;
        }
    }
    let startup_mode = restore_on_launch(&args) && !service::managed();
    let without_window = launch_without_window(&args);

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if !launch_without_window(&argv) {
                show_or_create_main_window(app);
            }
        }))
        .invoke_handler(tauri::generate_handler![
            commands::get_studio_state,
            startup::get_startup_state,
            startup::set_startup_enabled,
            startup::open_startup_settings,
            service::get_service_state,
            service::set_service_enabled,
            lighting::get_lighting_settings,
            lighting::set_startup_lighting,
            lighting::capture_startup_lighting,
            commands::apply_mode,
            commands::apply_preset,
            commands::save_custom_preset,
            commands::delete_custom_preset,
            commands::rename_custom_preset,
            commands::update_custom_preset,
            commands::blink_identify,
            commands::blink_identify_group,
            commands::update_prefs,
            commands::toggle_sync_paused,
            commands::turn_off_now,
            commands::restore_now,
            commands::undo_last,
            commands::restart_lighting_service,
            commands::open_log_file,
            commands::close_main_window,
            commands::drag_main_window,
        ])
        .setup(move |app| {
            let memory_handle = app.handle().clone();
            lighting::on_save_error(move |error| { let _ = memory_handle.emit("lighting-save-error", error); });
            match sync::load_prefs_checked() {
                Ok(prefs) => sync::PAUSED.store(prefs.sync_paused, Ordering::SeqCst),
                Err(error) => {
                    sync::PAUSED.store(true, Ordering::SeqCst);
                    sync::log_info(&format!("Automatic sync paused: {error}"));
                }
            }
            if startup_mode { sync::mark_startup_restore(); }
            setup_tray(app.handle())?;
            if service::managed() {
                let service_handle=app.handle().clone();
                service::subscribe(move || {let _=service_handle.emit("sync-changed",());});
            }

            let handle = app.handle().clone();
            let appearance_handle = app.handle().clone();
            let display_handle = app.handle().clone();
            power::start_power_watcher(move || {
                let _ = handle.emit("sync-changed", ());
            }, move || refresh_tray_appearance(&appearance_handle), move |state| {
                let _ = display_handle.emit("display-state-changed", state);
            });

            if startup_mode {
                let handle2 = app.handle().clone();
                std::thread::spawn(move || {
                    if let Err(error) = sync::restore_on_startup() {
                        sync::log_info(&format!("Startup restore failed: {error}"));
                        let _ = handle2.emit("sync-error", format!("启动灯光未恢复：{error}"));
                    }
                    let _ = handle2.emit("sync-changed", ());
                });
            }
            if !without_window {
                show_or_create_main_window(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Failed to build Lunivra");

    app.run(|_app_handle, event| {
        if let RunEvent::ExitRequested { code, api, .. } = event {
            // With Windows recovery enabled, no per-user tray daemon is needed.
            // Standalone mode retains its tray to receive display notifications.
            if code.is_none() && !service::managed() {
                api.prevent_exit();
            }
        }
    });
}
