use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbProbe {
    pub bus: String,
    pub address: u16,
    pub vid: u16,
    pub pid: u16,
    pub vendor: Option<String>,
    pub product: Option<String>,
    pub serial: Option<String>,
    /// cmsis-dap / stlink / jlink / ftdi / unknown
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptEntry {
    pub rel: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectConfig {
    pub interface_script: String,
    pub target_script: Option<String>,
    pub transport: String,
    pub serial: Option<String>,
    pub dap_backend: String,
    pub speed_khz: u32,
    pub reset: String,
    #[serde(default)]
    pub extra_config: Vec<String>,
    pub scripts_root: Option<String>,
    pub openocd_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvInfo {
    pub openocd_path: Option<String>,
    pub openocd_version: Option<String>,
    pub scripts_root: Option<String>,
    pub config_source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipSummary {
    pub core: Option<String>,
    pub cpuid: Option<String>,
    pub idcode: Option<String>,
    pub family: Option<String>,
    pub target_cfg: Option<String>,
    pub flash_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashSector {
    pub index: u32,
    pub start: u64,
    pub end: u64,
    pub size: u64,
    pub protected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashBank {
    pub index: u32,
    pub name: String,
    pub base: u64,
    pub size: u64,
    pub sectors: Vec<FlashSector>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipInfo {
    pub core: Option<String>,
    pub idcode: Option<String>,
    pub uid: Option<String>,
    pub flash_size: Option<u64>,
    pub banks: Vec<FlashBank>,
    pub rdp: Option<String>,
    pub raw: String,
    pub summary: ChipSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageJob {
    pub id: String,
    pub path: String,
    pub name: String,
    pub base_address: Option<u64>,
    pub size: u64,
    pub crc32: String,
    pub sha256: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramOptions {
    pub erase_mode: String,
    pub verify: bool,
    pub reset_after: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub stage: String,
    pub percent: u8,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub kbps: u32,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    pub kind: String,
    pub text: String,
    pub ts: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TclReply {
    pub ok: bool,
    pub output: String,
    pub error: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroDef {
    pub id: String,
    pub name: String,
    pub command: String,
    pub confirm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub seed_hex: String,
    pub mode: String,
    pub openocd_path: Option<String>,
    pub scripts_root: Option<String>,
    pub wallpaper: Option<String>,
    pub wallpaper_opacity: f32,
    pub rail_expanded: bool,
    pub pane_width: u32,
    pub console_open: bool,
    #[serde(default)]
    pub macros: Vec<MacroDef>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            seed_hex: "#00696E".into(),
            mode: "dark".into(),
            openocd_path: None,
            scripts_root: None,
            wallpaper: None,
            wallpaper_opacity: 0.35,
            rail_expanded: false,
            pane_width: 380,
            console_open: false,
            macros: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipsFile {
    pub version: u32,
    pub families: Vec<ChipFamily>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipFamily {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub target_cfg: String,
    pub flash_base: Option<u64>,
    pub idcode_addr: Option<u64>,
    pub idcode_mask: Option<u32>,
    pub idcode_match: Option<u32>,
    pub cpuid_part_no: Option<String>,
    pub mass_erase: Option<String>,
    #[serde(default)]
    pub unlock: Vec<String>,
    pub protect_off: Option<String>,
    pub option_read: Option<String>,
    pub option_write: Option<String>,
    pub rdp_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryReadResult {
    pub address: u64,
    pub data: Vec<u8>,
    pub width: u8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreRegisters {
    pub sp: Option<String>,
    pub pc: Option<String>,
    pub lr: Option<String>,
    pub xpsr: Option<String>,
    pub cfsr: Option<String>,
    pub hfsr: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DumpRequest {
    pub path: String,
    pub address: u64,
    pub length: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecksumInfo {
    pub size: u64,
    pub crc32: String,
    pub sha256: String,
}
