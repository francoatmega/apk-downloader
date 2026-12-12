mod commands;
mod login;
mod provider;
mod settings;
mod state;
mod vault;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let settings = settings::load(app.handle());
            app.manage(state::AppState::new(settings));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::check_apkeep,
            commands::pick_apkeep,
            commands::parse_input,
            commands::get_state,
            commands::pick_folder,
            commands::save_settings,
            commands::login,
            commands::cancel_login,
            commands::open_manual_login,
            commands::manual_login,
            commands::logout,
            commands::download,
            commands::cancel_download,
            commands::search,
            commands::reveal,
            commands::open_link,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
