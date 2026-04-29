mod commands;
mod config;
mod loupe;
mod tray;

use tauri::Manager;

use crate::commands::{get_config, set_config, AppState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    )
    .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let data_dir = config::loupex_data_dir().map_err(|e| e.to_string())?;
            let initial = config::read_or_init(&data_dir);
            app.manage(AppState::new(initial));

            tray::build(app).map_err(|e| e.to_string())?;

            std::thread::spawn(|| {
                loupe::capture::run_benchmark();
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_config, set_config])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
