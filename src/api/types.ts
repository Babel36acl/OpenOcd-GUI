/** 前后端共享的数据契约 —— Rust 侧一律 #[serde(rename_all = "camelCase")] */

export type BackendKind = 'openocd' | 'probe-rs'
export type LinkState = 'idle' | 'connecting' | 'connected' | 'error'
export type Transport = 'swd' | 'jtag' | 'dapdirect_swd'
export type DapBackend = 'auto' | 'hid' | 'usb_bulk'
export type ResetStrategy = 'normal' | 'connect_under_reset' | 'sysresetreq' | 'none'

export interface UsbProbe {
  bus: string
  address: number
  vid: number
  pid: number
  vendor: string | null
  product: string | null
  serial: string | null
  /** cmsis-dap / stlink / jlink / ftdi / unknown */
  kind: string
  label: string
}

export interface ScriptEntry {
  /** 相对 scripts 根的路径，例如 target/stm32f1x.cfg */
  rel: string
  name: string
}

export interface ConnectConfig {
  interfaceScript: string
  targetScript: string | null
  transport: Transport
  serial: string | null
  dapBackend: DapBackend
  speedKhz: number
  reset: ResetStrategy
  extraConfig: string[]
  scriptsRoot: string | null
  openocdPath: string | null
}

export interface EnvInfo {
  openocdPath: string | null
  openocdVersion: string | null
  scriptsRoot: string | null
  configSource: string
}

export interface ChipSummary {
  core: string | null
  cpuid: string | null
  idcode: string | null
  family: string | null
  targetCfg: string | null
  flashSize: number | null
}

export interface FlashSector {
  index: number
  start: number
  end: number
  size: number
  protected: boolean
}

export interface FlashBank {
  index: number
  name: string
  base: number
  size: number
  sectors: FlashSector[]
}

export interface ChipInfo {
  core: string | null
  idcode: string | null
  uid: string | null
  flashSize: number | null
  banks: FlashBank[]
  rdp: string | null
  raw: string
  summary: ChipSummary
}

export interface ImageJob {
  id: string
  path: string
  name: string
  /** ELF/HEX 由 OpenOCD 自行定位时为 null */
  baseAddress: number | null
  size: number
  crc32: string
  sha256: string
  enabled: boolean
}

export type EraseMode = 'sectors' | 'chip'

export interface ProgramOptions {
  eraseMode: EraseMode
  verify: boolean
  resetAfter: boolean
}

export interface ProgressEvent {
  stage: 'erase' | 'program' | 'verify' | 'dump' | 'generic'
  percent: number
  bytesDone: number
  bytesTotal: number
  kbps: number
  label: string
}

export type LogKind = 'cmd' | 'stdout' | 'stderr' | 'error' | 'info'

export interface LogEvent {
  kind: LogKind
  text: string
  ts: number
}

export type BackendStateEvent =
  | { state: 'idle' }
  | { state: 'connecting' }
  | { state: 'connected'; summary: ChipSummary }
  | { state: 'error'; message: string }

export interface TclReply {
  ok: boolean
  output: string
  error: string | null
  durationMs: number
}

export interface MacroDef {
  id: string
  name: string
  command: string
  /** 是否在运行前弹出高危确认 */
  confirm: boolean
}

export interface AppSettings {
  seedHex: string
  mode: 'light' | 'dark' | 'system'
  openocdPath: string | null
  scriptsRoot: string | null
  wallpaper: string | null
  wallpaperOpacity: number
  railExpanded: boolean
  paneWidth: number
  consoleOpen: boolean
  macros: MacroDef[]
}

export interface ChipsFile {
  version: number
  families: ChipFamily[]
}

export interface ChipFamily {
  id: string
  name: string
  vendor: string
  targetCfg: string
  flashBase: number | null
  /** 读取 IDCODE 的寄存器地址 */
  idcodeAddr: number | null
  idcodeMask: number | null
  idcodeMatch: number | null
  cpuidPartNo: string | null
  massErase: string | null
  unlock: string[]
  protectOff: string | null
  optionRead: string | null
  optionWrite: string | null
  rdpNote: string | null
}

export interface DumpRequest {
  path: string
  address: number
  length: number
}

export interface MemoryReadResult {
  address: number
  data: number[]
  width: number
}

export interface CoreRegisters {
  sp: string | null
  pc: string | null
  lr: string | null
  xpsr: string | null
  cfsr: string | null
  hfsr: string | null
}
