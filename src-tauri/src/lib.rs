mod commands;
mod config_generator;
mod port_checker;
mod process_manager;

use process_manager::{shutdown_all, AppState, SharedState};
use std::sync::{Arc, Mutex};
use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shared_state: SharedState = Arc::new(Mutex::new(AppState::new()));

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(shared_state)
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                let state = window.state::<SharedState>().inner().clone();
                let app = window.app_handle().clone();
                shutdown_all(&state, &app);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::get_logs,
            commands::clear_logs,
            commands::set_root_path,
            commands::init_portable_folders,
            commands::check_ports,
            commands::start_service,
            commands::stop_service,
            commands::reload_apache,
            commands::start_all,
            commands::stop_all,
            commands::open_quick_url,
            commands::open_www_folder,
            commands::open_terminal,
        ])
        .run(tauri::generate_context!())
        .expect("error while running HimServ application");
}
