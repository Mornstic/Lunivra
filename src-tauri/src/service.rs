//! One low-privilege Windows service owns the lighting engine. The UI is a client.
use crate::{commands, lighting, power, sync};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Services::*;

const NAME: &str = "LunivraLighting";
const MAX_FRAME: usize = 8 * 1024 * 1024;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DATA_FILES: [&str; 7] = [
    "studio_prefs.json",
    "color_profiles.json",
    "saved_on.json",
    "default_scene.json",
    "state.txt",
    "remembered_lighting.json",
    "startup_lighting.json",
];
static PROCESS: AtomicBool = AtomicBool::new(false);
static STOP: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
static STATUS_HANDLE: AtomicUsize = AtomicUsize::new(0);
static PORT: AtomicU16 = AtomicU16::new(0);
static CLIENTS: OnceLock<Mutex<Vec<TcpStream>>> = OnceLock::new();
static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static MANAGEMENT: Mutex<()> = Mutex::new(());
static SUBSCRIBED: AtomicBool = AtomicBool::new(false);
static BOOT_RECOVERY_RUNNING: AtomicBool = AtomicBool::new(false);

pub(crate) fn boot_recovery_running() -> bool {
    BOOT_RECOVERY_RUNNING.load(Ordering::SeqCst)
}

// Allow up to 72 seconds of waiting between boot attempts, plus SDK I/O time.
const BOOT_RETRY_DELAY: Duration = Duration::from_secs(3);
const BOOT_ATTEMPTS: usize = 25;

fn run_boot_recovery(
    mut attempt: impl FnMut() -> Result<bool, String>,
    mut wait_for_next: impl FnMut() -> bool,
) -> Result<bool, String> {
    let mut result = attempt();
    for _ in 1..BOOT_ATTEMPTS {
        if result.as_ref().is_ok_and(|restored| *restored) || !wait_for_next() {
            break;
        }
        result = attempt();
    }
    result
}

#[derive(Clone, Serialize, Deserialize)]
struct Config {
    version: u32,
    enabled: bool,
    owner_sid: String,
    source_data: PathBuf,
    secret: String,
    binary_version: String,
}
#[derive(Serialize, Deserialize)]
struct Endpoint {
    port: u16,
    pid: u32,
}
#[derive(Serialize, Deserialize)]
struct Request {
    token: String,
    command: String,
    args: Value,
}
#[derive(Serialize, Deserialize)]
struct Reply {
    result: Option<Value>,
    error: Option<String>,
}
#[derive(Serialize)]
pub struct ServiceState {
    pub installed: bool,
    pub enabled: bool,
    pub running: bool,
    pub needs_update: bool,
    pub error: Option<String>,
}

pub fn is_process() -> bool {
    PROCESS.load(Ordering::SeqCst)
}
pub fn stopping() -> bool {
    is_process() && *STOP.0.lock().unwrap_or_else(|e| e.into_inner())
}
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
fn known_folder(id: &windows::core::GUID) -> PathBuf {
    unsafe {
        let ptr = windows::Win32::UI::Shell::SHGetKnownFolderPath(
            id,
            windows::Win32::UI::Shell::KF_FLAG_DEFAULT,
            None,
        )
        .expect("Windows known folder unavailable");
        let text = ptr.to_string().expect("Windows known folder invalid");
        windows::Win32::System::Com::CoTaskMemFree(Some(ptr.0.cast()));
        PathBuf::from(text)
    }
}
pub fn root() -> PathBuf {
    known_folder(&windows::Win32::UI::Shell::FOLDERID_ProgramData).join("Lunivra")
}
pub fn data_dir() -> PathBuf {
    root().join("data")
}
fn config_path() -> PathBuf {
    root().join("service.json")
}
fn endpoint_path() -> PathBuf {
    data_dir().join("endpoint.json")
}
fn installed_exe() -> PathBuf {
    known_folder(&windows::Win32::UI::Shell::FOLDERID_ProgramFiles)
        .join("Lunivra/Lunivra.Service.exe")
}
fn config() -> Result<Option<Config>, String> {
    #[cfg(test)]
    {
        return Ok(None);
    }
    #[cfg(not(test))]
    match fs::read(config_path()) {
        Ok(bytes) => {
            let cfg: Config = serde_json::from_slice(&bytes).map_err(|_| "后台服务配置无法读取")?;
            if cfg.version != 1 || cfg.secret.len() != 64 {
                return Err("后台服务配置版本无效".into());
            }
            Ok(Some(cfg))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("无权访问后台服务，请使用安装服务的 Windows 账户".into()),
    }
}
pub fn managed() -> bool {
    // A damaged or inaccessible service configuration must not start a second
    // automatic lighting engine in the user session.
    !is_process()
        && config()
            .map(|cfg| cfg.is_some_and(|cfg| cfg.enabled))
            .unwrap_or(true)
}

fn write_frame(stream: &mut TcpStream, value: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_FRAME {
        return Err("后台消息过长".into());
    }
    stream
        .write_all(&(bytes.len() as u32).to_le_bytes())
        .and_then(|_| stream.write_all(&bytes))
        .map_err(|_| "后台服务连接已中断，请重试".into())
}
fn read_frame<T: DeserializeOwned>(stream: &mut TcpStream) -> Result<T, String> {
    let mut size = [0; 4];
    stream
        .read_exact(&mut size)
        .map_err(|_| "后台服务未响应，请在设置中检查服务".to_string())?;
    let size = u32::from_le_bytes(size) as usize;
    if size == 0 || size > MAX_FRAME {
        return Err("后台消息长度无效".into());
    }
    let mut bytes = vec![0; size];
    stream
        .read_exact(&mut bytes)
        .map_err(|_| "后台消息读取失败")?;
    serde_json::from_slice(&bytes).map_err(|_| "后台消息格式无效".into())
}
fn connect(cfg: &Config, timeout: Duration) -> Result<TcpStream, String> {
    let endpoint: Endpoint = serde_json::from_slice(
        &fs::read(endpoint_path()).map_err(|_| "后台服务尚未就绪，请在设置中重试")?,
    )
    .map_err(|_| "后台服务地址无效")?;
    if endpoint.port == 0 {
        return Err("后台服务地址无效".into());
    }
    let socket = TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], endpoint.port)),
        Duration::from_secs(2),
    )
    .map_err(|_| "后台服务未运行，请在设置中重试")?;
    socket
        .set_read_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    socket
        .set_write_timeout(Some(Duration::from_secs(3)))
        .map_err(|e| e.to_string())?;
    let _ = cfg;
    Ok(socket)
}
pub fn call<T: DeserializeOwned>(command: &str, args: Value) -> Option<Result<T, String>> {
    if is_process() {
        return None;
    }
    let cfg = match config() {
        Ok(Some(cfg)) if cfg.enabled => cfg,
        Ok(_) => return None,
        Err(error) => return Some(Err(error)),
    };
    Some((|| {
        let mut stream = connect(&cfg, Duration::from_secs(35))?;
        write_frame(
            &mut stream,
            &Request {
                token: cfg.secret,
                command: command.into(),
                args,
            },
        )?;
        let reply: Reply = read_frame(&mut stream)?;
        if let Some(error) = reply.error {
            return Err(error);
        }
        serde_json::from_value(reply.result.unwrap_or(Value::Null))
            .map_err(|_| "后台服务版本不匹配，请更新后台服务".into())
    })())
}
fn clients() -> &'static Mutex<Vec<TcpStream>> {
    CLIENTS.get_or_init(|| Mutex::new(Vec::new()))
}
pub fn notify() {
    if let Ok(mut sockets) = clients().lock() {
        sockets.retain_mut(|stream| write_frame(stream, &json!({"event":"sync-changed"})).is_ok());
    }
}
pub fn subscribe(callback: impl Fn() + Send + 'static) {
    if SUBSCRIBED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    std::thread::spawn(move || {
        // This reader sleeps in socket I/O. Retry only after a service restart.
        loop {
            let Ok(Some(cfg)) = config() else {
                SUBSCRIBED.store(false, Ordering::SeqCst);
                return;
            };
            if !cfg.enabled {
                SUBSCRIBED.store(false, Ordering::SeqCst);
                return;
            }
            let connected = (|| -> Result<(), String> {
                let mut stream = connect(&cfg, Duration::from_secs(5))?;
                write_frame(
                    &mut stream,
                    &Request {
                        token: cfg.secret,
                        command: "subscribe".into(),
                        args: Value::Null,
                    },
                )?;
                stream.set_read_timeout(None).map_err(|e| e.to_string())?;
                while read_frame::<Value>(&mut stream).is_ok() {
                    callback();
                }
                Err("后台服务连接已关闭".into())
            })();
            if connected.is_err() {
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    });
}

fn argument<T: DeserializeOwned>(value: &Value, key: &str) -> Result<T, String> {
    serde_json::from_value(value.get(key).cloned().unwrap_or(Value::Null))
        .map_err(|_| format!("无效参数：{key}"))
}
fn encoded<T: Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}
fn dispatch(command: &str, args: &Value) -> Result<Value, String> {
    match command {
        "hello" => Ok(json!({"version":env!("CARGO_PKG_VERSION")})),
        "get_studio_state" => encoded(commands::get_studio_state()?),
        "get_lighting_settings" => encoded(lighting::get_lighting_settings()?),
        "set_startup_lighting" => encoded(lighting::set_startup_lighting(argument(args, "mode")?)?),
        "capture_startup_lighting" => {
            encoded(lighting::capture_startup_lighting(argument(args, "name")?)?)
        }
        "apply_mode" => encoded(commands::apply_mode(argument(args, "req")?)?),
        "apply_preset" => encoded(commands::apply_preset(argument(args, "presetId")?)?),
        "save_custom_preset" => encoded(commands::save_custom_preset(argument(args, "name")?)?),
        "delete_custom_preset" => encoded(commands::delete_custom_preset(argument(args, "id")?)?),
        "rename_custom_preset" => encoded(commands::rename_custom_preset(
            argument(args, "id")?,
            argument(args, "name")?,
        )?),
        "update_custom_preset" => encoded(commands::update_custom_preset(argument(args, "id")?)?),
        "blink_identify" => {
            commands::blink_identify(argument(args, "deviceId")?, argument(args, "zoneIndex")?)?;
            Ok(Value::Null)
        }
        "blink_identify_group" => {
            commands::blink_identify_group(argument(args, "deviceIds")?)?;
            Ok(Value::Null)
        }
        "update_prefs" => encoded(commands::update_prefs(
            argument(args, "ramSync")?,
            argument(args, "caseSync")?,
            argument(args, "appearance")?,
            argument(args, "previewMotion")?,
            argument(args, "zoneKey")?,
            argument(args, "zoneAlias")?,
            argument(args, "zoneHidden")?,
        )?),
        "toggle_sync_paused" => {
            let paused = argument(args, "paused")?;
            sync::set_sync_paused(paused)?;
            if !paused {
                power::request_reconcile();
            }
            encoded(commands::get_studio_state()?)
        }
        "turn_off_now" => encoded(commands::turn_off_now()?),
        "restore_now" => encoded(commands::restore_now()?),
        "retry_startup_lighting" => encoded(commands::retry_startup_lighting()?),
        "undo_last" => encoded(commands::undo_last()?),
        _ => Err("后台服务不支持该操作".into()),
    }
}
fn authorize(request: &Request, cfg: &Config) -> bool {
    request.token.len() == cfg.secret.len()
        && request
            .token
            .bytes()
            .zip(cfg.secret.bytes())
            .fold(0u8, |v, (a, b)| v | (a ^ b))
            == 0
}
fn serve(mut socket: TcpStream, cfg: &Config) {
    let _ = socket.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = socket.set_write_timeout(Some(Duration::from_secs(2)));
    let result = (|| -> Result<(), String> {
        let request: Request = read_frame(&mut socket)?;
        if !authorize(&request, cfg) {
            return Err("后台请求未授权".into());
        }
        if stopping() {
            return Err("后台服务正在停止，请稍后重试".into());
        }
        if request.command == "subscribe" {
            write_frame(&mut socket, &json!({"event":"sync-changed"}))?;
            let mut subscribers = clients().lock().map_err(|_| "后台通知不可用")?;
            if subscribers.len() >= 8 {
                return Err("后台通知连接过多，请关闭多余界面".into());
            }
            subscribers.push(socket.try_clone().map_err(|e| e.to_string())?);
            return Ok(());
        }
        let result = dispatch(&request.command, &request.args);
        let reply = match result {
            Ok(value) => Reply {
                result: Some(value),
                error: None,
            },
            Err(error) => Reply {
                result: None,
                error: Some(error),
            },
        };
        write_frame(&mut socket, &reply)?;
        if !["get_studio_state", "get_lighting_settings", "hello"]
            .contains(&request.command.as_str())
        {
            notify();
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = write_frame(
            &mut socket,
            &Reply {
                result: None,
                error: Some(error),
            },
        );
    }
}

fn report(state: SERVICE_STATUS_CURRENT_STATE, exit_code: u32) {
    let handle = SERVICE_STATUS_HANDLE(STATUS_HANDLE.load(Ordering::SeqCst) as *mut _);
    let status = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: state,
        dwControlsAccepted: if state == SERVICE_RUNNING {
            SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN | SERVICE_ACCEPT_POWEREVENT
        } else {
            0
        },
        dwWin32ExitCode: exit_code,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: if state == SERVICE_START_PENDING || state == SERVICE_STOP_PENDING {
            1
        } else {
            0
        },
        dwWaitHint: if state == SERVICE_START_PENDING || state == SERVICE_STOP_PENDING {
            30000
        } else {
            0
        },
    };
    unsafe {
        let _ = SetServiceStatus(handle, &status);
    }
}
unsafe extern "system" fn handler(
    control: u32,
    event: u32,
    data: *mut std::ffi::c_void,
    _: *mut std::ffi::c_void,
) -> u32 {
    match control {
        SERVICE_CONTROL_STOP | SERVICE_CONTROL_SHUTDOWN => {
            report(SERVICE_STOP_PENDING, 0);
            if let Ok(mut stop) = STOP.0.lock() {
                *stop = true;
                STOP.1.notify_all();
            }
        }
        SERVICE_CONTROL_POWEREVENT => power::service_power_event(event, data),
        SERVICE_CONTROL_INTERROGATE => report(SERVICE_RUNNING, 0),
        _ => {}
    }
    0
}
unsafe extern "system" fn service_main(_: u32, _: *mut PWSTR) {
    let name = wide(NAME);
    let Ok(handle) = RegisterServiceCtrlHandlerExW(PCWSTR(name.as_ptr()), Some(handler), None)
    else {
        return;
    };
    STATUS_HANDLE.store(handle.0 as usize, Ordering::SeqCst);
    report(SERVICE_START_PENDING, 0);
    let result = run_service(handle);
    if let Err(error) = &result {
        sync::log_info(&format!("Service stopped: {error}"));
    }
    report(SERVICE_STOPPED, if result.is_ok() { 0 } else { 1 });
}
fn run_service(handle: SERVICE_STATUS_HANDLE) -> Result<(), String> {
    let cfg = config()?.filter(|v| v.enabled).ok_or("后台恢复未启用")?;
    let listener =
        TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    PORT.store(port, Ordering::SeqCst);
    sync::atomic_write(
        &endpoint_path(),
        &serde_json::to_vec(&Endpoint {
            port,
            pid: std::process::id(),
        })
        .map_err(|e| e.to_string())?,
    )?;
    sync::PAUSED.store(sync::load_prefs_checked()?.sync_paused, Ordering::SeqCst);
    lighting::on_save_error(|_| notify());
    power::start_service_watcher(handle, notify)?;
    crate::color::seed_recent_snapshot();
    BOOT_RECOVERY_RUNNING.store(true, Ordering::SeqCst);
    sync::mark_startup_restore();
    report(SERVICE_RUNNING, 0);
    let server = std::thread::spawn(move || {
        for connection in listener.incoming() {
            if *STOP.0.lock().unwrap_or_else(|e| e.into_inner()) {
                break;
            }
            let Ok(socket) = connection else {
                continue;
            };
            if IN_FLIGHT.fetch_add(1, Ordering::SeqCst) >= 16 {
                IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
                continue;
            }
            let cfg = cfg.clone();
            std::thread::spawn(move || {
                serve(socket, &cfg);
                IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    let recovery = std::thread::spawn(|| {
        sync::prepare_startup_restore();
        // A live SDK socket does not guarantee device enumeration has finished.
        let result = run_boot_recovery(sync::restore_pending_startup, || {
            if !sync::startup_restore_pending() { return false; }
            let stop = STOP.0.lock().unwrap_or_else(|e| e.into_inner());
            let (stop, _) = STOP
                .1
                .wait_timeout_while(stop, BOOT_RETRY_DELAY, |stop| !*stop)
                .unwrap_or_else(|e| e.into_inner());
            !*stop && sync::startup_restore_pending()
        });
        BOOT_RECOVERY_RUNNING.store(false, Ordering::SeqCst);
        sync::publish_startup_failure(&result);
        notify();
    });
    let mut stop = STOP.0.lock().map_err(|_| "服务退出状态不可用")?;
    while !*stop {
        stop = STOP.1.wait(stop).map_err(|_| "服务退出状态不可用")?;
    }
    drop(stop);
    sync::cancel_startup_restore();
    for _ in 0..600 {
        if IN_FLIGHT.load(Ordering::SeqCst) == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = recovery.join();
    let flushed = sync::flush_when_idle();
    if let Ok(mut sockets) = clients().lock() {
        for socket in sockets.drain(..) {
            let _ = socket.shutdown(Shutdown::Both);
        }
    }
    let _ = TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port));
    let _ = server.join();
    flushed
}
pub fn run_dispatcher() -> Result<(), String> {
    PROCESS.store(true, Ordering::SeqCst);
    let mut name = wide(NAME);
    let table = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: PWSTR(name.as_mut_ptr()),
            lpServiceProc: Some(service_main),
        },
        SERVICE_TABLE_ENTRYW::default(),
    ];
    unsafe {
        StartServiceCtrlDispatcherW(table.as_ptr())
            .map_err(|e| format!("无法连接 Windows 服务管理器：{e}"))
    }
}

struct ServiceHandle(SC_HANDLE);
impl Drop for ServiceHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseServiceHandle(self.0);
        }
    }
}
fn service_info() -> Result<Option<(bool, bool, String, SERVICE_STATUS_CURRENT_STATE)>, String> {
    unsafe {
        let manager = ServiceHandle(
            OpenSCManagerW(None, None, SC_MANAGER_CONNECT).map_err(|e| e.to_string())?,
        );
        let name = wide(NAME);
        let service = match OpenServiceW(
            manager.0,
            PCWSTR(name.as_ptr()),
            SERVICE_QUERY_CONFIG | SERVICE_QUERY_STATUS,
        ) {
            Ok(h) => ServiceHandle(h),
            Err(e) if e.code().0 as u32 == 0x80070424 => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        let mut status = SERVICE_STATUS_PROCESS::default();
        let mut needed = 0;
        let bytes = std::slice::from_raw_parts_mut(
            (&mut status as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
            std::mem::size_of_val(&status),
        );
        QueryServiceStatusEx(service.0, SC_STATUS_PROCESS_INFO, Some(bytes), &mut needed)
            .map_err(|e| e.to_string())?;
        let _ = QueryServiceConfigW(service.0, None, 0, &mut needed);
        let mut buffer = vec![
            0usize;
            (needed as usize + std::mem::size_of::<usize>() - 1)
                / std::mem::size_of::<usize>()
        ];
        QueryServiceConfigW(
            service.0,
            Some(buffer.as_mut_ptr().cast()),
            (buffer.len() * std::mem::size_of::<usize>()) as u32,
            &mut needed,
        )
        .map_err(|e| e.to_string())?;
        let configuration = &*buffer.as_ptr().cast::<QUERY_SERVICE_CONFIGW>();
        Ok(Some((
            configuration.dwStartType == SERVICE_AUTO_START,
            status.dwCurrentState == SERVICE_RUNNING,
            configuration
                .lpBinaryPathName
                .to_string()
                .map_err(|e| e.to_string())?,
            status.dwCurrentState,
        )))
    }
}
#[tauri::command(async)]
pub fn get_service_state() -> Result<ServiceState, String> {
    let info = service_info()?;
    let cfg = config()?;
    let mut state = ServiceState {
        installed: info.is_some(),
        enabled: info.as_ref().is_some_and(|v| v.0) && cfg.as_ref().is_some_and(|v| v.enabled),
        running: info.as_ref().is_some_and(|v| v.1),
        needs_update: cfg
            .as_ref()
            .is_some_and(|v| v.binary_version != env!("CARGO_PKG_VERSION")),
        error: None,
    };
    if state.enabled && !state.running {
        state.error = Some("后台服务未运行，请点击重试".into());
    }
    if state.enabled && state.running {
        if let Some(Err(error)) = call::<Value>("hello", Value::Null) {
            state.error = Some(error);
        }
    }
    Ok(state)
}

fn system_tool(name: &str) -> PathBuf {
    let mut buffer = [0u16; 32768];
    let len = unsafe {
        windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut buffer))
    } as usize;
    assert!(len > 0 && len < buffer.len());
    PathBuf::from(String::from_utf16_lossy(&buffer[..len])).join(name)
}
fn execute(name: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(system_tool(name))
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "{name} 未完成（{}）",
            output.status.code().unwrap_or(-1)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
fn owner_sid() -> Result<String, String> {
    let csv = execute("whoami.exe", &["/user", "/fo", "csv", "/nh"])?;
    let sid = csv.split(',').last().unwrap_or("").trim().trim_matches('"');
    if !valid_sid(sid) {
        return Err("无法确认 Windows 账户".into());
    }
    Ok(sid.into())
}
fn valid_sid(sid: &str) -> bool {
    sid.starts_with("S-1-5-")
        && sid.len() < 190
        && sid
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'S' || b == b'-')
}
fn backup_data(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for name in DATA_FILES {
        let source = from.join(name);
        if source.is_file() {
            fs::copy(source, to.join(name)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
fn sc(args: &[&str]) -> Result<String, String> {
    execute("sc.exe", args)
}
fn stop_service() -> Result<(), String> {
    if service_info()?.is_some_and(|v| v.3 != SERVICE_STOPPED) {
        let _ = sc(&["stop", NAME]);
    }
    for _ in 0..150 {
        if service_info()?.is_none_or(|v| v.3 == SERVICE_STOPPED) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Err("后台服务未及时停止，原配置已保留".into())
}
fn protect(path: &Path, owner: &str, data: bool) -> Result<(), String> {
    let owner_right = if data {
        format!("*{owner}:(OI)(CI)M")
    } else {
        format!("*{owner}:(OI)(CI)RX")
    };
    execute(
        "icacls.exe",
        &[
            path.to_str().ok_or("安装路径无效")?,
            "/inheritance:r",
            "/grant:r",
            "*S-1-5-18:(OI)(CI)F",
            "*S-1-5-32-544:(OI)(CI)F",
            if data {
                "*S-1-5-19:(OI)(CI)M"
            } else {
                "*S-1-5-19:(OI)(CI)RX"
            },
            &owner_right,
        ],
    )?;
    Ok(())
}
fn check_path(path: &Path) -> Result<(), String> {
    use std::os::windows::fs::MetadataExt;
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_attributes() & 0x400 != 0 {
            return Err("安装位置包含目录链接，未作更改".into());
        }
    }
    Ok(())
}
pub fn configure_elevated(enabled: bool, owner: &str, source: &Path) -> Result<(), String> {
    if !valid_sid(owner)
        || !source.is_absolute()
        || source.file_name().is_none_or(|v| v != "OpenRGBDisplaySync")
    {
        return Err("服务安装参数无效".into());
    }
    let previous = config()?;
    let owned_driver_before = previous.as_ref().is_some_and(|v| v.enabled)
        && root().join("openrgb-automation.json").is_file();
    let original_image = fs::read(installed_exe()).ok();
    let original_service = service_info()?;
    let expected = format!("\"{}\" --service", installed_exe().display());
    if original_service
        .as_ref()
        .is_some_and(|v| !v.2.eq_ignore_ascii_case(&expected))
    {
        return Err("同名服务由其他程序占用，未作更改".into());
    }
    if previous.as_ref().is_some_and(|v| v.owner_sid != owner) {
        return Err("后台服务已由另一 Windows 账户管理".into());
    }
    let result = configure_impl(enabled, owner, source);
    if result.is_err() {
        let _ = stop_service();
        if owned_driver_before {
            let _ = crate::driver::take(&root());
        } else {
            let _ = crate::driver::restore(&root());
        }
        if let Some(cfg) = &previous {
            let _ =
                sync::atomic_write(&config_path(), &serde_json::to_vec(cfg).unwrap_or_default());
            if let Some(image) = &original_image {
                let _ = fs::write(installed_exe(), image);
            }
            if original_service.is_some() {
                let _ = sc(&[
                    "config",
                    NAME,
                    "start=",
                    if cfg.enabled { "auto" } else { "demand" },
                ]);
            }
            if original_service.as_ref().is_some_and(|v| v.1) {
                let _ = sc(&["start", NAME]);
            }
        } else {
            if original_service.is_none() && service_info()?.is_some() {
                let _ = sc(&["delete", NAME]);
            }
            if config_path().is_file() {
                let _ = fs::rename(
                    config_path(),
                    root().join(format!(
                        "failed-service-{}.json",
                        chrono::Local::now().format("%Y%m%d-%H%M%S-%3f")
                    )),
                );
            }
        }
    }
    result
}
fn configure_impl(enabled: bool, owner: &str, source: &Path) -> Result<(), String> {
    if !valid_sid(owner)
        || !source.is_absolute()
        || source.file_name().is_none_or(|v| v != "OpenRGBDisplaySync")
    {
        return Err("服务安装参数无效".into());
    }
    let destination = installed_exe();
    let bin = destination.parent().ok_or("服务安装路径无效")?;
    for path in [
        root(),
        data_dir(),
        bin.to_path_buf(),
        destination.clone(),
        bin.join("Lunivra.Service.stage.exe"),
    ] {
        check_path(&path)?;
    }
    if let Some((_, _, command, _)) = service_info()? {
        let expected = format!("\"{}\" --service", destination.display());
        if !command.eq_ignore_ascii_case(&expected) {
            return Err("同名服务由其他程序占用，未作更改".into());
        }
    }
    fs::create_dir_all(root()).map_err(|e| e.to_string())?;
    protect(&root(), owner, false)?;
    fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    protect(&data_dir(), owner, true)?;
    let previous = config()?;
    if previous.as_ref().is_some_and(|cfg| cfg.owner_sid != owner) {
        return Err("后台服务已由另一 Windows 账户管理".into());
    }
    let timestamp = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f").to_string();
    stop_service()?;
    if !enabled {
        crate::driver::restore(&root())?;
        if previous.is_some() {
            backup_data(
                source,
                &root()
                    .join("backups")
                    .join(format!("before-disable-{timestamp}")),
            )?;
            backup_data(&data_dir(), source)?;
        }
        if service_info()?.is_some() {
            sc(&["config", NAME, "start=", "demand"])?;
        }
        if let Some(mut cfg) = previous {
            cfg.enabled = false;
            sync::atomic_write(
                &config_path(),
                &serde_json::to_vec(&cfg).map_err(|e| e.to_string())?,
            )?;
        }
        return Ok(());
    }
    // Do not silently rewrite or replace the independent hardware driver service.
    sc(&["query", "OpenRGB"])
        .map_err(|_| "请先安装 OpenRGB 系统服务，再启用开机恢复灯光".to_string())?;
    execute(
        "WindowsPowerShell/v1.0/powershell.exe",
        &[
            "-NoProfile",
            "-Command",
            "Start-Service -Name OpenRGB -ErrorAction Stop",
        ],
    )?;
    crate::driver::take(&root())?;
    fs::create_dir_all(bin).map_err(|e| e.to_string())?;
    protect(bin, owner, false)?;
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    if executable != destination {
        if destination.exists() {
            fs::copy(
                &destination,
                bin.join(format!("Lunivra.Service-{timestamp}.exe")),
            )
            .map_err(|e| e.to_string())?;
        }
        let stage = bin.join("Lunivra.Service.stage.exe");
        fs::copy(&executable, &stage).map_err(|e| e.to_string())?;
        if fs::read(&stage).map_err(|e| e.to_string())?
            != fs::read(&executable).map_err(|e| e.to_string())?
        {
            return Err("服务程序校验失败".into());
        }
        fs::copy(&stage, &destination).map_err(|e| e.to_string())?;
    }
    if previous.is_none() || previous.as_ref().is_some_and(|v| !v.enabled) {
        backup_data(
            &data_dir(),
            &root()
                .join("backups")
                .join(format!("before-enable-{timestamp}")),
        )?;
        backup_data(source, &data_dir())?;
    }
    let secret = match &previous {
        Some(cfg) => cfg.secret.clone(),
        None => execute(
            "WindowsPowerShell/v1.0/powershell.exe",
            &[
                "-NoProfile",
                "-Command",
                "[guid]::NewGuid().ToString('N')+[guid]::NewGuid().ToString('N')",
            ],
        )?,
    };
    let cfg = Config {
        version: 1,
        enabled: true,
        owner_sid: owner.into(),
        source_data: source.into(),
        secret,
        binary_version: env!("CARGO_PKG_VERSION").into(),
    };
    sync::atomic_write(
        &config_path(),
        &serde_json::to_vec(&cfg).map_err(|e| e.to_string())?,
    )?;
    let command = format!("\"{}\" --service", destination.display());
    if service_info()?.is_none() {
        sc(&[
            "create",
            NAME,
            "binPath=",
            &command,
            "start=",
            "auto",
            "obj=",
            "NT AUTHORITY\\LocalService",
            "depend=",
            "OpenRGB",
            "DisplayName=",
            "Lunivra Lighting",
        ])?;
    } else {
        sc(&[
            "config",
            NAME,
            "binPath=",
            &command,
            "start=",
            "auto",
            "obj=",
            "NT AUTHORITY\\LocalService",
            "depend=",
            "OpenRGB",
        ])?;
    }
    sc(&[
        "description",
        NAME,
        "Lunivra lighting recovery and display synchronization. No desktop window.",
    ])?;
    sc(&[
        "failure",
        NAME,
        "reset=",
        "86400",
        "actions=",
        "restart/5000/restart/15000/restart/30000",
    ])?;
    sc(&["start", NAME])?;
    for _ in 0..100 {
        if service_info()?.is_some_and(|v| v.1) {
            if let Some(Ok(_)) = call::<Value>("hello", Value::Null) {
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("后台服务未能就绪，正在恢复原设置".into())
}
fn run_elevated(executable: &Path, arguments: &str) -> Result<u32, String> {
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::UI::Shell::{
        ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    };
    let file = wide(executable.to_str().ok_or("程序路径无效")?);
    let parameters = wide(arguments);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: 0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut info)
            .map_err(|_| "未完成 Windows 管理员授权，设置未更改".to_string())?;
        let waited = WaitForSingleObject(info.hProcess, 120000);
        let mut code = 1;
        let result = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        result.map_err(|e| e.to_string())?;
        if waited.0 != 0 {
            return Err("Windows 服务操作尚未完成，请稍后检查状态".into());
        }
        Ok(code)
    }
}
fn elevate(enabled: bool) -> Result<(), String> {
    let owner = owner_sid()?;
    let source = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or("无法确认用户数据目录")?
        .join("OpenRGBDisplaySync");
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let arguments = format!(
        "--configure-service {} {} \"{}\"",
        if enabled { "enable" } else { "disable" },
        owner,
        source.display()
    );
    if run_elevated(&executable, &arguments)? != 0 {
        return Err(fs::read_to_string(source.join("service-setup-error.txt"))
            .unwrap_or_else(|_| "后台服务设置未完成，请重试".into()));
    }
    Ok(())
}
pub fn restart_driver() -> Result<(), String> {
    let _guard = MANAGEMENT.lock().map_err(|_| "后台设置暂不可用")?;
    // Restart-Service -Force stops dependent services. Restore our dependency
    // only if it was running, and leave OpenRGB's startup/recovery policy intact.
    let script = "$ErrorActionPreference='Stop'; $s=Get-Service -Name LunivraLighting -ErrorAction SilentlyContinue; $resume=$s -and $s.Status -eq 'Running'; try { Restart-Service -Name OpenRGB -Force -ErrorAction Stop } finally { if($resume) { Start-Service -Name LunivraLighting -ErrorAction Stop } }";
    let arguments = format!("-NoProfile -WindowStyle Hidden -Command \"{script}\"");
    if run_elevated(
        &system_tool("WindowsPowerShell/v1.0/powershell.exe"),
        &arguments,
    )? != 0
    {
        return Err("重启灯控服务失败，请检查 OpenRGB 和后台服务状态".into());
    }
    Ok(())
}
#[tauri::command(async)]
pub fn set_service_enabled(app: tauri::AppHandle, enabled: bool) -> Result<ServiceState, String> {
    let _guard = MANAGEMENT.lock().map_err(|_| "后台设置暂不可用")?;
    sync::cancel_startup_restore();
    sync::flush_when_idle()?;
    elevate(enabled)?;
    lighting::reset_cache();
    sync::PAUSED.store(sync::load_prefs_checked()?.sync_paused, Ordering::SeqCst);
    let state = get_service_state()?;
    if enabled && state.enabled && state.running && state.error.is_none() {
        // Remove only our owned legacy entries after the service is confirmed.
        crate::startup::retire_login_startup()?;
        subscribe(move || {
            use tauri::Emitter;
            let _ = app.emit("sync-changed", ());
        });
    }
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_recovery_waits_for_board_past_old_cutoff_and_stops_on_completion() {
        let elapsed = std::cell::Cell::new(Duration::ZERO);
        let detected_after = Duration::from_millis(15_525);
        let result = run_boot_recovery(
            || {
                if elapsed.get() >= detected_after { Ok(true) }
                else { Err("board not enumerated yet".into()) }
            },
            || { elapsed.set(elapsed.get() + BOOT_RETRY_DELAY); true },
        );
        assert_eq!(result, Ok(true));
        assert_eq!(elapsed.get(), Duration::from_secs(18));
    }

    #[test]
    fn boot_recovery_has_a_limit_and_respects_cancellation() {
        let mut attempts = 0;
        assert!(run_boot_recovery(|| { attempts += 1; Err("offline".into()) }, || true).is_err());
        assert_eq!(attempts, BOOT_ATTEMPTS);
        let mut attempts = 0;
        assert!(run_boot_recovery(|| { attempts += 1; Err("offline".into()) }, || false).is_err());
        assert_eq!(attempts, 1);
    }
    #[test]
    fn ipc_rejects_missing_credentials_and_unknown_commands() {
        let cfg = Config {
            version: 1,
            enabled: true,
            owner_sid: "S-1-5-21-1".into(),
            source_data: PathBuf::new(),
            secret: "a".repeat(64),
            binary_version: "test".into(),
        };
        assert!(!authorize(
            &Request {
                token: "".into(),
                command: "hello".into(),
                args: Value::Null
            },
            &cfg
        ));
        assert!(!authorize(
            &Request {
                token: "b".repeat(64),
                command: "hello".into(),
                args: Value::Null
            },
            &cfg
        ));
        assert!(authorize(
            &Request {
                token: cfg.secret.clone(),
                command: "hello".into(),
                args: Value::Null
            },
            &cfg
        ));
        assert!(dispatch("execute", &json!({"path":"anything"})).is_err());
        assert!(argument::<String>(&json!({"id":5}), "id").is_err());
        assert!(!valid_sid("S-1-5-21 & injected"));
    }
    #[test]
    fn framing_bounds_are_enforced_before_allocation() {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .write_all(&((MAX_FRAME + 1) as u32).to_le_bytes())
                .unwrap();
        });
        let mut socket = TcpStream::connect(address).unwrap();
        assert!(read_frame::<Value>(&mut socket)
            .unwrap_err()
            .contains("长度"));
        server.join().unwrap();
    }
}
