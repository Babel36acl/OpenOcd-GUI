use tauri::State;

use crate::chips;
use crate::env;
use crate::images;
use crate::model::*;
use crate::scripts;
use crate::state::AppState;

#[tauri::command]
pub fn scan_usb_probes() -> Result<Vec<UsbProbe>, String> {
    crate::usb::scan()
}

#[tauri::command]
pub async fn detect_env(hint: Option<String>) -> EnvInfo {
    env::detect(hint.as_deref()).await
}

#[tauri::command]
pub fn list_scripts(root: Option<String>, kind: String) -> Vec<ScriptEntry> {
    scripts::list(root.as_deref(), &kind)
}

#[tauri::command]
pub async fn connect_target(
    state: State<'_, AppState>,
    cfg: ConnectConfig,
) -> Result<ChipInfo, String> {
    state.backend.connect(&cfg).await
}

#[tauri::command]
pub async fn blind_probe(
    state: State<'_, AppState>,
    cfg: ConnectConfig,
) -> Result<ChipInfo, String> {
    let mut cfg = cfg;
    cfg.target_script = None;
    state.backend.connect(&cfg).await
}

#[tauri::command]
pub async fn disconnect_target(state: State<'_, AppState>) -> Result<(), String> {
    state.backend.disconnect().await;
    Ok(())
}

#[tauri::command]
pub async fn read_chip_info(state: State<'_, AppState>) -> Result<ChipInfo, String> {
    state.backend.read_chip_info().await
}

#[tauri::command]
pub async fn tcl(state: State<'_, AppState>, command: String) -> Result<TclReply, String> {
    state.backend.exec(&command).await
}

#[tauri::command]
pub async fn program_images(
    state: State<'_, AppState>,
    images: Vec<ImageJob>,
    opts: ProgramOptions,
) -> Result<(), String> {
    state.backend.program(&images, &opts).await
}

#[tauri::command]
pub async fn verify_image(
    state: State<'_, AppState>,
    path: String,
    base_address: Option<u64>,
) -> Result<String, String> {
    state.backend.verify_image(&path, base_address).await
}

#[tauri::command]
pub async fn erase_sectors(
    state: State<'_, AppState>,
    bank: u32,
    sectors: Vec<u32>,
) -> Result<(), String> {
    state.backend.erase_sectors(bank, &sectors).await
}

#[tauri::command]
pub async fn erase_address(
    state: State<'_, AppState>,
    start: u64,
    length: u64,
) -> Result<(), String> {
    state.backend.erase_address(start, length).await
}

#[tauri::command]
pub async fn mass_erase(state: State<'_, AppState>) -> Result<(), String> {
    state.backend.mass_erase().await
}

#[tauri::command]
pub async fn unlock_flash(state: State<'_, AppState>) -> Result<String, String> {
    state.backend.unlock().await
}

#[tauri::command]
pub async fn recover_brick(
    state: State<'_, AppState>,
    cfg: ConnectConfig,
) -> Result<ChipInfo, String> {
    state.backend.recover(&cfg).await
}

#[tauri::command]
pub async fn read_option_bytes(state: State<'_, AppState>) -> Result<String, String> {
    state.backend.read_option_bytes().await
}

#[tauri::command]
pub async fn write_option_bytes(
    state: State<'_, AppState>,
    value: String,
) -> Result<String, String> {
    state.backend.write_option_bytes(&value).await
}

#[tauri::command]
pub async fn dump_image(state: State<'_, AppState>, req: DumpRequest) -> Result<String, String> {
    state.backend.dump_image(&req).await
}

#[tauri::command]
pub async fn target_action(state: State<'_, AppState>, action: String) -> Result<String, String> {
    state.backend.target_action(&action).await
}

#[tauri::command]
pub async fn read_memory(
    state: State<'_, AppState>,
    address: u64,
    length: u64,
    width: u8,
) -> Result<MemoryReadResult, String> {
    state.backend.read_memory(address, length, width).await
}

#[tauri::command]
pub async fn write_memory(
    state: State<'_, AppState>,
    address: u64,
    value: u64,
    width: u8,
) -> Result<(), String> {
    state.backend.write_memory(address, value, width).await
}

#[tauri::command]
pub async fn read_registers(state: State<'_, AppState>) -> Result<CoreRegisters, String> {
    state.backend.read_registers().await
}

#[tauri::command]
pub fn inspect_images(paths: Vec<String>) -> Result<Vec<ImageJob>, String> {
    images::inspect(paths)
}

#[tauri::command]
pub fn checksum_file(path: String) -> Result<ChecksumInfo, String> {
    images::checksum(&path)
}

#[tauri::command]
pub async fn load_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(state.settings.lock().await.clone())
}

#[tauri::command]
pub async fn save_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&state.settings_path, text).map_err(|e| e.to_string())?;
    *state.settings.lock().await = settings;
    Ok(())
}

#[tauri::command]
pub async fn load_chips(state: State<'_, AppState>) -> Result<ChipsFile, String> {
    Ok(chips::load(&state.chips_path))
}

#[tauri::command]
pub async fn save_chips(state: State<'_, AppState>, chips: ChipsFile) -> Result<(), String> {
    chips::save(&state.chips_path, &chips)?;
    state.backend.set_chips(chips).await;
    Ok(())
}

#[tauri::command]
pub async fn chips_path(state: State<'_, AppState>) -> Result<String, String> {
    Ok(state.chips_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| format!("读文件失败 {path}: {e}"))
}

#[tauri::command]
pub fn export_command(commands: Vec<String>) -> String {
    commands.join("\n")
}
