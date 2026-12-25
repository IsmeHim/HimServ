use crate::config_generator::{
    ensure_portable_directories, find_httpd_exe, find_mailpit_exe, find_mysql_exe,
    generate_apache_config, generate_mysql_config, resolve_apache_root, resolve_mysql_base,
};
use crate::port_checker::check_service_ports;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const MAX_LOGS: usize = 500;
const CONFIG_FILE_NAME: &str = "himserv.config.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceKind {
    Apache,
    Mysql,
    Mailpit,
}

impl ServiceKind {
    pub fn as_id(&self) -> &'static str {
        match self {
            ServiceKind::Apache => "apache",
            ServiceKind::Mysql => "mysql",
            ServiceKind::Mailpit => "mailpit",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            ServiceKind::Apache => "Apache",
            ServiceKind::Mysql => "MySQL",
            ServiceKind::Mailpit => "Mailpit",
        }
    }

    pub fn ports(&self) -> Vec<u16> {
        match self {
            ServiceKind::Apache => vec![80],
            ServiceKind::Mysql => vec![3306],
            ServiceKind::Mailpit => vec![1025, 8025],
        }
    }

    pub fn from_id(id: &str) -> Result<Self, String> {
        match id.to_lowercase().as_str() {
            "apache" => Ok(ServiceKind::Apache),
            "mysql" => Ok(ServiceKind::Mysql),
            "mailpit" => Ok(ServiceKind::Mailpit),
            _ => Err(format!("ไม่รู้จัก Service: {}", id)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub service: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceStatusInfo {
    pub id: String,
    pub name: String,
    pub running: bool,
    pub pid: Option<u32>,
    pub ports: Vec<u16>,
    pub binary_found: bool,
    pub binary_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemSnapshot {
    pub app_version: String,
    pub php_version: Option<String>,
    pub root_path: String,
    pub services: Vec<ServiceStatusInfo>,
    pub all_running: bool,
    pub any_running: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct PersistedConfig {
    root_path: String,
}

pub struct AppState {
    pub root_path: PathBuf,
    pub php_version: Option<String>,
    pub processes: HashMap<ServiceKind, Child>,
    pub logs: Vec<LogEntry>,
}

pub type SharedState = Arc<Mutex<AppState>>;

fn apply_no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

fn is_unsafe_auto_create_dir(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|name| {
            let lower = name.to_lowercase();
            lower == "desktop" || lower == "downloads"
        })
        .unwrap_or(false)
}

fn has_himserv_binaries(path: &Path) -> bool {
    find_httpd_exe(path).is_some()
        || find_mysql_exe(path, "mysqld.exe").is_some()
        || find_mailpit_exe(path).is_some()
}

pub fn is_unsafe_root_dir(path: &Path) -> bool {
    is_unsafe_auto_create_dir(path)
}

fn config_file_path() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("HimServ").join("config.json");
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join(CONFIG_FILE_NAME);
        }
    }
    PathBuf::from(CONFIG_FILE_NAME)
}

fn detect_default_root_path() -> PathBuf {
    // 1. Explicit environment variable override (handy for custom dev setups)
    if let Ok(env_root) = std::env::var("HIMSERV_ROOT") {
        let p = PathBuf::from(env_root.trim());
        if p.exists() {
            return p;
        }
    }

    let exe_dir_opt = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()));

    let is_dev_target = exe_dir_opt
        .as_ref()
        .map(|d| {
            let s = d.to_string_lossy().to_lowercase();
            s.contains("target\\debug") || s.contains("target\\release")
        })
        .unwrap_or(false);

    // 2. True Portable priority: if running a release exe next to real HimServ binaries, use that folder immediately.
    if !is_dev_target {
        if let Some(ref exe_dir) = exe_dir_opt {
            if has_himserv_binaries(exe_dir) {
                return exe_dir.clone();
            }
        }
    }

    // 3. Persisted user selection in %APPDATA%\HimServ\config.json (never clutters Desktop!)
    let cfg_path = config_file_path();
    if let Ok(content) = fs::read_to_string(&cfg_path) {
        if let Ok(parsed) = serde_json::from_str::<PersistedConfig>(&content) {
            let p = PathBuf::from(&parsed.root_path);
            if p.exists() && !is_unsafe_auto_create_dir(&p) {
                return p;
            }
        }
    }

    // 4. Smart fallback: auto-detect C:\HimServ if it already contains binaries
    let default_portable = PathBuf::from(r"C:\HimServ");
    if has_himserv_binaries(&default_portable) || default_portable.join("bin").is_dir() {
        return default_portable;
    }

    // 5. Dev fallback: workspace root when running via `cargo/tauri dev`
    if is_dev_target {
        if let Ok(cwd) = std::env::current_dir() {
            if cwd.ends_with("src-tauri") {
                if let Some(parent) = cwd.parent() {
                    return parent.to_path_buf();
                }
            }
            return cwd;
        }
    }

    // 6. Final fallback: exe directory (without auto-creating folders on Desktop/Downloads)
    exe_dir_opt.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

pub fn save_root_path_config(root: &Path) {
    let cfg = PersistedConfig {
        root_path: root.to_string_lossy().to_string(),
    };
    let cfg_path = config_file_path();
    if let Some(parent) = cfg_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&cfg) {
        let _ = fs::write(cfg_path, json);
    }
}

/// Detects exact PHP version (e.g., "8.6.0") from `bin/php/php.exe` or `php-cgi.exe` without popping a console window.
pub fn detect_php_version(root: &Path) -> Option<String> {
    let php_dir = root.join("bin").join("php");
    let candidates = [php_dir.join("php.exe"), php_dir.join("php-cgi.exe")];
    let exe = candidates.into_iter().find(|p| p.is_file())?;

    let mut cmd = Command::new(exe);
    cmd.arg("-v")
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    apply_no_window(&mut cmd);

    let output = cmd.output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Example line: "PHP 8.6.0 (cli) (built: ...)" or "PHP 8.6.0 (cgi-fcgi) ..."
    let first_line = stdout.lines().next()?.trim();
    let mut parts = first_line.split_whitespace();
    if parts.next()?.eq_ignore_ascii_case("PHP") {
        let ver = parts.next()?.trim();
        if !ver.is_empty() && ver.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return Some(ver.to_string());
        }
    }
    None
}

impl AppState {
    pub fn new() -> Self {
        let root_path = detect_default_root_path();
        let php_version = detect_php_version(&root_path);
        let mut logs = Vec::new();
        if is_unsafe_auto_create_dir(&root_path) && !has_himserv_binaries(&root_path) {
            logs.push(LogEntry {
                timestamp: Local::now().format("%H:%M:%S").to_string(),
                level: "warn".to_string(),
                service: "HimServ".to_string(),
                message: format!(
                    "ตรวจพบว่าเปิดจาก {} — กรุณากดปุ่มโฟลเดอร์ด้านบนเพื่อเลือกโฟลเดอร์หลัก (เช่น C:\\HimServ) หรือวาง himserv.exe ไว้ในโฟลเดอร์หลักแล้วสร้าง Shortcut แทน",
                    root_path.display()
                ),
            });
        } else {
            logs.push(LogEntry {
                timestamp: Local::now().format("%H:%M:%S").to_string(),
                level: "info".to_string(),
                service: "HimServ".to_string(),
                message: format!("พร้อมทำงาน — Root Path: {}", root_path.display()),
            });
        }
        Self {
            root_path,
            php_version,
            processes: HashMap::new(),
            logs,
        }
    }

    /// Reconciles tracked child processes so exited processes are removed immediately.
    pub fn reconcile_processes(&mut self) {
        let keys: Vec<ServiceKind> = self.processes.keys().copied().collect();
        for key in keys {
            if let Some(child) = self.processes.get_mut(&key) {
                match child.try_wait() {
                    Ok(Some(_status)) => {
                        self.processes.remove(&key);
                    }
                    Ok(None) => {}
                    Err(_) => {
                        self.processes.remove(&key);
                    }
                }
            }
        }
    }

    pub fn build_snapshot(&mut self) -> SystemSnapshot {
        self.reconcile_processes();
        let root = self.root_path.clone();

        let kinds = [ServiceKind::Apache, ServiceKind::Mysql, ServiceKind::Mailpit];
        let mut services = Vec::with_capacity(kinds.len());

        for kind in kinds {
            let pid = self.processes.get(&kind).map(|c| c.id());
            let running = pid.is_some();
            let (binary_found, binary_path) = match kind {
                ServiceKind::Apache => match find_httpd_exe(&root) {
                    Some(p) => (true, p.to_string_lossy().to_string()),
                    None => (
                        false,
                        root.join("bin").join("apache").join("bin").join("httpd.exe")
                            .to_string_lossy()
                            .to_string(),
                    ),
                },
                ServiceKind::Mysql => match find_mysql_exe(&root, "mysqld.exe") {
                    Some(p) => (true, p.to_string_lossy().to_string()),
                    None => (
                        false,
                        root.join("bin").join("mysql").join("bin").join("mysqld.exe")
                            .to_string_lossy()
                            .to_string(),
                    ),
                },
                ServiceKind::Mailpit => match find_mailpit_exe(&root) {
                    Some(p) => (true, p.to_string_lossy().to_string()),
                    None => (
                        false,
                        root.join("bin").join("mailpit").join("mailpit.exe")
                            .to_string_lossy()
                            .to_string(),
                    ),
                },
            };

            services.push(ServiceStatusInfo {
                id: kind.as_id().to_string(),
                name: kind.display_name().to_string(),
                running,
                pid,
                ports: kind.ports(),
                binary_found,
                binary_path,
            });
        }

        let all_running = services.iter().all(|s| s.running);
        let any_running = services.iter().any(|s| s.running);

        SystemSnapshot {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            php_version: self.php_version.clone(),
            root_path: root.to_string_lossy().to_string(),
            services,
            all_running,
            any_running,
        }
    }
}

pub fn push_log(
    state: &SharedState,
    app: &AppHandle,
    level: &str,
    service: &str,
    message: impl Into<String>,
) {
    let entry = LogEntry {
        timestamp: Local::now().format("%H:%M:%S").to_string(),
        level: level.to_string(),
        service: service.to_string(),
        message: message.into(),
    };

    if let Ok(mut guard) = state.lock() {
        guard.logs.push(entry.clone());
        if guard.logs.len() > MAX_LOGS {
            let overflow = guard.logs.len() - MAX_LOGS;
            guard.logs.drain(0..overflow);
        }
    }

    let _ = app.emit("himserv://log", entry);
}

pub fn emit_status(state: &SharedState, app: &AppHandle) -> SystemSnapshot {
    let snapshot = {
        let mut guard = state.lock().expect("AppState mutex poisoned");
        guard.build_snapshot()
    };
    let _ = app.emit("himserv://status", snapshot.clone());
    snapshot
}

fn spawn_stream_reader<R: std::io::Read + Send + 'static>(
    reader: R,
    state: SharedState,
    app: AppHandle,
    service_name: String,
    level: String,
) {
    thread::spawn(move || {
        let buf = BufReader::new(reader);
        for line in buf.lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                push_log(&state, &app, &level, &service_name, trimmed.to_string());
            }
        }
    });
}

fn is_mysql_data_empty(data_dir: &Path) -> bool {
    if !data_dir.exists() {
        return true;
    }
    let has_system_db = data_dir.join("mysql").is_dir() || data_dir.join("ibdata1").is_file();
    if has_system_db {
        return false;
    }
    match fs::read_dir(data_dir) {
        Ok(mut entries) => entries.next().is_none(),
        Err(_) => true,
    }
}

/// Auto-initializes MySQL data directory with `--initialize-insecure` on first run.
fn auto_initialize_mysql_if_needed(
    state: &SharedState,
    app: &AppHandle,
    root: &Path,
    mysqld_exe: &Path,
) -> Result<(), String> {
    let data_dir = root.join("data").join("mysql");
    fs::create_dir_all(&data_dir)
        .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ data/mysql: {}", e))?;

    if !is_mysql_data_empty(&data_dir) {
        return Ok(());
    }

    push_log(
        state,
        app,
        "info",
        "MySQL",
        "ตรวจพบว่า /data/mysql ว่าง — กำลังตั้งค่าฐานข้อมูลครั้งแรก (--initialize-insecure)...",
    );

    let mysql_base = resolve_mysql_base(root);
    let mut init_cmd = Command::new(mysqld_exe);
    init_cmd
        .arg("--initialize-insecure")
        .arg(format!("--basedir={}", mysql_base.display()))
        .arg(format!("--datadir={}", data_dir.display()))
        .current_dir(&mysql_base)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    apply_no_window(&mut init_cmd);

    let output = init_cmd
        .output()
        .map_err(|e| format!("ไม่สามารถรัน mysqld --initialize-insecure ได้: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let err_msg = format!("การตั้งค่า MySQL ครั้งแรกล้มเหลว: {}", stderr);
        push_log(state, app, "error", "MySQL", &err_msg);
        return Err(err_msg);
    }

    push_log(
        state,
        app,
        "success",
        "MySQL",
        "ตั้งค่าฐานข้อมูล MySQL สำเร็จแล้ว (user: root, password: ว่าง)",
    );
    Ok(())
}

/// Starts a single service in the background without popping up a Windows CMD console.
pub fn start_service(
    state: &SharedState,
    app: &AppHandle,
    kind: ServiceKind,
) -> Result<SystemSnapshot, String> {
    let root = {
        let mut guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.reconcile_processes();
        if guard.processes.contains_key(&kind) {
            push_log(
                state,
                app,
                "warn",
                kind.display_name(),
                format!("{} กำลังทำงานอยู่แล้ว", kind.display_name()),
            );
            return Ok(guard.build_snapshot());
        }
        guard.root_path.clone()
    };

    // Ensure portable directory tree exists (never pollute Desktop or Downloads)
    if !is_unsafe_auto_create_dir(&root) {
        let _ = ensure_portable_directories(&root);
    }

    // Check port availability before spawning
    if let Err(port_err) = check_service_ports(kind.as_id()) {
        push_log(state, app, "error", kind.display_name(), &port_err);
        return Err(port_err);
    }

    let mut child = match kind {
        ServiceKind::Apache => {
            let httpd_exe = find_httpd_exe(&root).ok_or_else(|| {
                let msg = format!(
                    "ไม่พบไฟล์ httpd.exe ใน {}\\bin\\apache\\ (กรุณาวางไฟล์ Apache Lounge ตามคู่มือ README.md)",
                    root.display()
                );
                push_log(state, app, "error", "Apache", &msg);
                msg
            })?;

            let conf_path = generate_apache_config(&root)?;
            push_log(
                state,
                app,
                "info",
                "Apache",
                format!("อัปเดตไฟล์คอนฟิก: {}", conf_path.display()),
            );

            let apache_root = resolve_apache_root(&root);
            let php_dir = root.join("bin").join("php");
            let current_path = std::env::var("PATH").unwrap_or_default();
            let apache_path_env = format!("{};{}", php_dir.display(), current_path);

            let mut cmd = Command::new(&httpd_exe);
            cmd.arg("-f")
                .arg(&conf_path)
                .env("PATH", apache_path_env)
                .current_dir(&apache_root)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            apply_no_window(&mut cmd);

            cmd.spawn()
                .map_err(|e| format!("ไม่สามารถเริ่ม Apache ได้: {}", e))?
        }

        ServiceKind::Mysql => {
            let mysqld_exe = find_mysql_exe(&root, "mysqld.exe").ok_or_else(|| {
                let msg = format!(
                    "ไม่พบไฟล์ mysqld.exe ใน {}\\bin\\mysql\\ (กรุณาวางไฟล์ MySQL Community ZIP ตามคู่มือ README.md)",
                    root.display()
                );
                push_log(state, app, "error", "MySQL", &msg);
                msg
            })?;

            let ini_path = generate_mysql_config(&root)?;
            push_log(
                state,
                app,
                "info",
                "MySQL",
                format!("อัปเดตไฟล์คอนฟิก: {}", ini_path.display()),
            );

            auto_initialize_mysql_if_needed(state, app, &root, &mysqld_exe)?;

            let mysql_base = resolve_mysql_base(&root);
            let mut cmd = Command::new(&mysqld_exe);
            cmd.arg(format!("--defaults-file={}", ini_path.display()))
                .arg("--console")
                .current_dir(&mysql_base)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            apply_no_window(&mut cmd);

            cmd.spawn()
                .map_err(|e| format!("ไม่สามารถเริ่ม MySQL ได้: {}", e))?
        }

        ServiceKind::Mailpit => {
            let mailpit_exe = find_mailpit_exe(&root).ok_or_else(|| {
                let msg = format!(
                    "ไม่พบไฟล์ mailpit.exe ใน {}\\bin\\mailpit\\ (กรุณาวางไฟล์ Mailpit ตามคู่มือ README.md)",
                    root.display()
                );
                push_log(state, app, "error", "Mailpit", &msg);
                msg
            })?;

            let mut cmd = Command::new(&mailpit_exe);
            cmd.args(["--smtp", "127.0.0.1:1025", "--listen", "127.0.0.1:8025"])
                .current_dir(root.join("bin").join("mailpit"))
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            apply_no_window(&mut cmd);

            cmd.spawn()
                .map_err(|e| format!("ไม่สามารถเริ่ม Mailpit ได้: {}", e))?
        }
    };

    let pid = child.id();

    // Stream stdout & stderr into real-time UI log drawer
    if let Some(stdout) = child.stdout.take() {
        spawn_stream_reader(
            stdout,
            Arc::clone(state),
            app.clone(),
            kind.display_name().to_string(),
            "info".to_string(),
        );
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_stream_reader(
            stderr,
            Arc::clone(state),
            app.clone(),
            kind.display_name().to_string(),
            "warn".to_string(),
        );
    }

    {
        let mut guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.processes.insert(kind, child);
    }

    push_log(
        state,
        app,
        "success",
        kind.display_name(),
        format!("เริ่มทำงาน {} สำเร็จ (PID: {})", kind.display_name(), pid),
    );

    Ok(emit_status(state, app))
}

/// Gracefully stops a running service (using `mysqladmin shutdown` for MySQL).
pub fn stop_service(
    state: &SharedState,
    app: &AppHandle,
    kind: ServiceKind,
) -> Result<SystemSnapshot, String> {
    let (maybe_child, root) = {
        let mut guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.reconcile_processes();
        (guard.processes.remove(&kind), guard.root_path.clone())
    };

    let Some(mut child) = maybe_child else {
        return Ok(emit_status(state, app));
    };

    let pid = child.id();

    match kind {
        ServiceKind::Mysql => {
            push_log(
                state,
                app,
                "info",
                "MySQL",
                "กำลังปิด MySQL อย่างปลอดภัยด้วย mysqladmin shutdown...",
            );

            let mut graceful_sent = false;
            if let Some(mysqladmin_exe) = find_mysql_exe(&root, "mysqladmin.exe") {
                let mut cmd = Command::new(&mysqladmin_exe);
                cmd.args([
                    "-u",
                    "root",
                    "--host=127.0.0.1",
                    "--port=3306",
                    "shutdown",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null());
                apply_no_window(&mut cmd);

                if let Ok(status) = cmd.status() {
                    if status.success() {
                        graceful_sent = true;
                    }
                }
            }

            // Wait up to 8 seconds for mysqld to flush buffers and exit cleanly
            let deadline = Instant::now() + Duration::from_secs(8);
            let mut exited = false;
            while Instant::now() < deadline {
                if let Ok(Some(_)) = child.try_wait() {
                    exited = true;
                    break;
                }
                thread::sleep(Duration::from_millis(200));
            }

            if !exited {
                if graceful_sent {
                    push_log(
                        state,
                        app,
                        "warn",
                        "MySQL",
                        "MySQL ไม่ตอบสนองภายใน 8 วินาที — กำลังบังคับปิด Process",
                    );
                }
                let _ = child.kill();
                let _ = child.wait();
            }
        }

        ServiceKind::Apache => {
            // Apache on Windows spawns a worker child process; terminate the process tree cleanly
            #[cfg(windows)]
            {
                let mut kill_tree = Command::new("taskkill");
                kill_tree
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                apply_no_window(&mut kill_tree);
                let _ = kill_tree.status();
            }
            let _ = child.kill();
            let _ = child.wait();
        }

        ServiceKind::Mailpit => {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    push_log(
        state,
        app,
        "info",
        kind.display_name(),
        format!("หยุดการทำงาน {} เรียบร้อยแล้ว (PID: {})", kind.display_name(), pid),
    );

    Ok(emit_status(state, app))
}

/// Regenerates `httpd.conf` and reloads Apache cleanly.
pub fn reload_apache(state: &SharedState, app: &AppHandle) -> Result<SystemSnapshot, String> {
    push_log(
        state,
        app,
        "info",
        "Apache",
        "กำลังรีโหลดการตั้งค่า Apache (httpd.conf)...",
    );

    let was_running = {
        let mut guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.reconcile_processes();
        guard.processes.contains_key(&ServiceKind::Apache)
    };

    if was_running {
        stop_service(state, app, ServiceKind::Apache)?;
        thread::sleep(Duration::from_millis(350));
    }

    start_service(state, app, ServiceKind::Apache)
}

/// Gracefully shuts down all running child processes when closing the application.
pub fn shutdown_all(state: &SharedState, app: &AppHandle) {
    let order = [ServiceKind::Mysql, ServiceKind::Apache, ServiceKind::Mailpit];
    for kind in order {
        let is_running = {
            let mut guard = match state.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            guard.reconcile_processes();
            guard.processes.contains_key(&kind)
        };
        if is_running {
            let _ = stop_service(state, app, kind);
        }
    }
}
