use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::Mutex;

use crate::backend::OpenOcdBackend;
use crate::model::AppSettings;

pub struct AppState {
    pub settings: Mutex<AppSettings>,
    pub settings_path: PathBuf,
    pub chips_path: PathBuf,
    pub backend: Arc<OpenOcdBackend>,
}

pub fn config_dir() -> PathBuf {
    if cfg!(windows) {
        if let Some(p) = std::env::var_os("APPDATA") {
            return PathBuf::from(p).join("OpenOCD Studio");
        }
    } else if let Some(p) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(p).join("openocd-studio");
    } else if let Some(h) = std::env::var_os("HOME") {
        return PathBuf::from(h).join(".config").join("openocd-studio");
    }
    PathBuf::from(".openocd-studio")
}
