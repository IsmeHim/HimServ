use crate::config_generator::{ensure_portable_directories, resolve_apache_root, resolve_mysql_base};
use crate::port_checker::{check_all_ports, PortCheckResult};
use crate::process_manager::{
    detect_php_version, emit_status, is_unsafe_root_dir, push_log,
    reload_apache as pm_reload_apache, save_root_path_config,
    start_service as pm_start_service, stop_service as pm_stop_service, LogEntry, ServiceKind,
    SharedState, SystemSnapshot,
};
use std::path::PathBuf;
use std::process::Command;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
pub fn get_status(state: State<'_, SharedState>) -> Result<SystemSnapshot, String> {
    let mut guard = state.lock().map_err(|_| "State lock failed".to_string())?;
    Ok(guard.build_snapshot())
}

#[tauri::command]
pub fn get_logs(state: State<'_, SharedState>) -> Result<Vec<LogEntry>, String> {
    let guard = state.lock().map_err(|_| "State lock failed".to_string())?;
    Ok(guard.logs.clone())
}

#[tauri::command]
pub fn clear_logs(state: State<'_, SharedState>) -> Result<(), String> {
    let mut guard = state.lock().map_err(|_| "State lock failed".to_string())?;
    guard.logs.clear();
    Ok(())
}

#[tauri::command]
pub fn set_root_path(
    path: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SystemSnapshot, String> {
    let new_root = PathBuf::from(path.trim());
    if !new_root.exists() {
        return Err(format!("ไม่พบโฟลเดอร์: {}", new_root.display()));
    }
    if is_unsafe_root_dir(&new_root) {
        return Err(
            "ไม่แนะนำให้เลือก Desktop หรือ Downloads เป็นโฟลเดอร์หลัก กรุณาเลือกโฟลเดอร์เฉพาะ เช่น C:\\HimServ"
                .to_string(),
        );
    }

    {
        let mut guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.reconcile_processes();
        if !guard.processes.is_empty() {
            return Err("กรุณาหยุด Service ทั้งหมดก่อนเปลี่ยนโฟลเดอร์หลัก (Root Path)".to_string());
        }
        guard.root_path = new_root.clone();
        guard.php_version = detect_php_version(&new_root);
    }

    save_root_path_config(&new_root);
    let created = ensure_portable_directories(&new_root)?;

    push_log(
        &state,
        &app,
        "info",
        "HimServ",
        format!("เปลี่ยน Root Path เป็น: {}", new_root.display()),
    );

    if !created.is_empty() {
        push_log(
            &state,
            &app,
            "info",
            "HimServ",
            format!("สร้างโครงสร้างโฟลเดอร์อัตโนมัติ: {}", created.join(", ")),
        );
    }

    Ok(emit_status(&state, &app))
}

#[tauri::command]
pub fn init_portable_folders(
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SystemSnapshot, String> {
    let root = {
        let guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.root_path.clone()
    };

    let created = ensure_portable_directories(&root)?;
    if created.is_empty() {
        push_log(
            &state,
            &app,
            "info",
            "HimServ",
            "โครงสร้างโฟลเดอร์พกพาครบถ้วนแล้ว",
        );
    } else {
        push_log(
            &state,
            &app,
            "success",
            "HimServ",
            format!("สร้างโฟลเดอร์ใหม่: {}", created.join(", ")),
        );
    }

    Ok(emit_status(&state, &app))
}

#[tauri::command]
pub fn check_ports() -> Vec<PortCheckResult> {
    check_all_ports()
}

#[tauri::command]
pub async fn start_service(
    service: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SystemSnapshot, String> {
    let kind = ServiceKind::from_id(&service)?;
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || pm_start_service(&shared, &app, kind))
        .await
        .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn stop_service(
    service: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SystemSnapshot, String> {
    let kind = ServiceKind::from_id(&service)?;
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || pm_stop_service(&shared, &app, kind))
        .await
        .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn reload_apache(
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SystemSnapshot, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || pm_reload_apache(&shared, &app))
        .await
        .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn start_all(
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SystemSnapshot, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut errors = Vec::new();
        for kind in [ServiceKind::Apache, ServiceKind::Mysql, ServiceKind::Mailpit] {
            if let Err(err) = pm_start_service(&shared, &app, kind) {
                errors.push(format!("{}: {}", kind.display_name(), err));
            }
        }
        let snapshot = emit_status(&shared, &app);
        if errors.is_empty() {
            Ok(snapshot)
        } else {
            Err(errors.join(" | "))
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn stop_all(
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SystemSnapshot, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        for kind in [ServiceKind::Mysql, ServiceKind::Apache, ServiceKind::Mailpit] {
            let _ = pm_stop_service(&shared, &app, kind);
        }
        Ok(emit_status(&shared, &app))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub fn open_quick_url(url: String, app: AppHandle) -> Result<(), String> {
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|e| format!("ไม่สามารถเปิด URL {} ได้: {}", url, e))
}

#[tauri::command]
pub fn open_www_folder(
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<(), String> {
    let www_path = {
        let guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.root_path.join("www")
    };

    if !www_path.exists() {
        let _ = std::fs::create_dir_all(&www_path);
    }

    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(&www_path)
            .spawn()
            .map_err(|e| format!("ไม่สามารถเปิด File Explorer ได้: {}", e))?;
    }

    #[cfg(not(windows))]
    {
        app.opener()
            .open_path(www_path.to_string_lossy().to_string(), None::<&str>)
            .map_err(|e| format!("ไม่สามารถเปิดโฟลเดอร์ได้: {}", e))?;
    }

    push_log(
        &state,
        &app,
        "info",
        "HimServ",
        format!("เปิดโฟลเดอร์: {}", www_path.display()),
    );
    Ok(())
}

#[tauri::command]
pub fn open_terminal(
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<(), String> {
    let root = {
        let guard = state.lock().map_err(|_| "State lock failed".to_string())?;
        guard.root_path.clone()
    };

    let www_dir = root.join("www");
    if !www_dir.exists() {
        let _ = std::fs::create_dir_all(&www_dir);
    }

    let php_dir = root.join("bin").join("php");
    let mysql_base = resolve_mysql_base(&root);
    let mysql_bin = mysql_base.join("bin");
    let mailpit_dir = root.join("bin").join("mailpit");
    let apache_bin = resolve_apache_root(&root).join("bin");

    let current_path = std::env::var("PATH").unwrap_or_default();
    let extra_paths = [
        php_dir.to_string_lossy().to_string(),
        mysql_bin.to_string_lossy().to_string(),
        mysql_base.to_string_lossy().to_string(),
        mailpit_dir.to_string_lossy().to_string(),
        apache_bin.to_string_lossy().to_string(),
    ];
    let new_path = format!("{};{}", extra_paths.join(";"), current_path);

    let init_banner = format!(
        "Write-Host 'HimServ Dev Terminal' -ForegroundColor Cyan; Write-Host 'PATH ready: PHP, MySQL, Mailpit, Apache' -ForegroundColor DarkGray; Set-Location '{}'",
        www_dir.display().to_string().replace('\'', "''")
    );

    // Prefer Windows Terminal (wt.exe), fall back to PowerShell
    let wt_result = Command::new("wt.exe")
        .env("PATH", &new_path)
        .args([
            "-d",
            &www_dir.to_string_lossy(),
            "powershell.exe",
            "-NoExit",
            "-Command",
            &init_banner,
        ])
        .spawn();

    if wt_result.is_err() {
        Command::new("powershell.exe")
            .env("PATH", &new_path)
            .current_dir(&www_dir)
            .args(["-NoExit", "-Command", &init_banner])
            .spawn()
            .map_err(|e| format!("ไม่สามารถเปิด Terminal ได้: {}", e))?;
    }

    push_log(
        &state,
        &app,
        "info",
        "HimServ",
        "เปิด Dev Terminal พร้อมตั้งค่า PATH (PHP, MySQL, Mailpit) แล้ว",
    );
    Ok(())
}
