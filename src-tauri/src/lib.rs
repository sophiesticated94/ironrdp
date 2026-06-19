pub mod app_state;
pub mod commands;
pub mod core;
pub mod events;
pub mod plugins;
pub mod storage;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(app_state::AppState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::health_check,
            commands::connections::list_connection_profiles,
            commands::connections::create_connection_profile,
            commands::connections::update_connection_profile,
            commands::connections::delete_connection_profile,
            commands::sessions::connect_session,
            commands::sessions::disconnect_session,
            commands::sessions::list_sessions,
            commands::sessions::send_session_input,
            commands::plugins::list_plugins,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
