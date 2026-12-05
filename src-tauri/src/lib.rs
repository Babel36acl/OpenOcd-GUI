mod backend;
mod chips;
mod commands;
mod env;
mod images;
mod model;
mod parse;
#[allow(dead_code)]
mod probe_rs;
mod process;
mod scripts;
mod state;
mod tcl;
mod usb;

use std::sync::Arc;

use tauri::Manager;

use backend::OpenOcdBackend;
use model::AppSettings;
use state::{config_dir, AppState};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = config_dir();
            let _ = std::fs::create_dir_all(&dir);
            let settings_path = dir.join("settings.json");
            let chips_path = dir.join("chips.json");

            let settings = std::fs::read_to_string(&settings_path)
                .ok()
                .and_then(|s| serde_json::from_str::<AppSettings>(&s).ok())
                .unwrap_or_default();

            let chips = chips::load(&chips_path);
            let backend = Arc::new(OpenOcdBackend::new(app.handle().clone(), chips));

            app.manage(AppState {
                settings: tokio::sync::Mutex::new(settings),
                settings_path,
                chips_path,
                backend,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::scan_usb_probes,
            commands::detect_env,
            commands::list_scripts,
            commands::connect_target,
            commands::blind_probe,
            commands::disconnect_target,
            commands::read_chip_info,
            commands::tcl,
            commands::program_images,
            commands::verify_image,
            commands::erase_sectors,
            commands::erase_address,
            commands::mass_erase,
            commands::unlock_flash,
            commands::recover_brick,
            commands::read_option_bytes,
            commands::write_option_bytes,
            commands::dump_image,
            commands::target_action,
            commands::read_memory,
            commands::write_memory,
            commands::read_registers,
            commands::inspect_images,
            commands::checksum_file,
            commands::load_settings,
            commands::save_settings,
            commands::load_chips,
            commands::save_chips,
            commands::chips_path,
            commands::read_text_file,
            commands::export_command,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                let app = window.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    if let Some(state) = app.try_state::<AppState>() {
                        state.backend.disconnect().await;
                    }
                });
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running OpenOCD Studio");
}
