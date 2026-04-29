use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;

use crate::config::{loupex_data_dir, write as write_config, LoupeXConfig};

pub struct AppState {
    pub config: Arc<Mutex<LoupeXConfig>>,
}

impl AppState {
    pub fn new(initial: LoupeXConfig) -> Self {
        Self {
            config: Arc::new(Mutex::new(initial)),
        }
    }
}

#[tauri::command]
pub async fn get_config(state: State<'_, AppState>) -> Result<LoupeXConfig, String> {
    let cfg = {
        let guard = state.config.lock().map_err(|e| e.to_string())?;
        guard.clone()
    };
    Ok(cfg)
}

#[tauri::command]
pub async fn set_config(
    state: State<'_, AppState>,
    config: LoupeXConfig,
) -> Result<(), String> {
    let mut sanitized = config.sanitized();
    sanitized.meta.updated_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let dir = loupex_data_dir().map_err(|e| e.to_string())?;
    write_config(&dir, &sanitized).map_err(|e| e.to_string())?;

    let mut guard = state.config.lock().map_err(|e| e.to_string())?;
    *guard = sanitized;
    Ok(())
}
