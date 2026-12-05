import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type {
  AppSettings,
  BackendStateEvent,
  ChipInfo,
  ChipsFile,
  ConnectConfig,
  CoreRegisters,
  DumpRequest,
  EnvInfo,
  ImageJob,
  LogEvent,
  MemoryReadResult,
  ProgressEvent,
  ProgramOptions,
  ScriptEntry,
  TclReply,
  UsbProbe,
} from './types'
import * as mock from './mock'

export const isTauri =
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in (window as unknown as Record<string, unknown>)

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri) return mock.invoke<T>(cmd, args)
  return invoke<T>(cmd, args)
}

/* ---------------- 探针与脚本 ---------------- */

export const scanUsb = () => call<UsbProbe[]>('scan_usb_probes')

export const detectEnv = (hint?: string | null) => call<EnvInfo>('detect_env', { hint: hint ?? null })

export const listScripts = (root: string | null, kind: 'interface' | 'target') =>
  call<ScriptEntry[]>('list_scripts', { root, kind })

/* ---------------- 会话 ---------------- */

export const connectTarget = (cfg: ConnectConfig) => call<ChipInfo>('connect_target', { cfg })
export const disconnectTarget = () => call<void>('disconnect_target')
export const blindProbe = (cfg: ConnectConfig) => call<ChipInfo>('blind_probe', { cfg })
export const readChipInfo = () => call<ChipInfo>('read_chip_info')
export const tcl = (command: string) => call<TclReply>('tcl', { command })

/* ---------------- 烧录 / 擦除 / 回读 ---------------- */

export const programImages = (images: ImageJob[], opts: ProgramOptions) =>
  call<void>('program_images', { images, opts })

export const verifyImage = (path: string, baseAddress: number | null) =>
  call<string>('verify_image', { path, baseAddress })

export const eraseSectors = (bank: number, sectors: number[]) =>
  call<void>('erase_sectors', { bank, sectors })

export const eraseAddress = (start: number, length: number) =>
  call<void>('erase_address', { start, length })

export const massErase = () => call<void>('mass_erase')
export const unlockFlash = () => call<string>('unlock_flash')
export const recoverBrick = (cfg: ConnectConfig) => call<ChipInfo>('recover_brick', { cfg })
export const readOptionBytes = () => call<string>('read_option_bytes')
export const writeOptionBytes = (value: string) => call<string>('write_option_bytes', { value })

export const dumpImage = (req: DumpRequest) => call<string>('dump_image', { req })

/* ---------------- 目标控制 / 速查 ---------------- */

export const targetAction = (action: 'halt' | 'resume' | 'reset_run' | 'reset_halt' | 'poll') =>
  call<string>('target_action', { action })

export const readMemory = (address: number, length: number, width: 8 | 16 | 32) =>
  call<MemoryReadResult>('read_memory', { address, length, width })

export const writeMemory = (address: number, value: number, width: 8 | 16 | 32) =>
  call<void>('write_memory', { address, value, width })

export const readRegisters = () => call<CoreRegisters>('read_registers')

/* ---------------- 镜像元数据 ---------------- */

export const inspectImages = (paths: string[]) => call<ImageJob[]>('inspect_images', { paths })
export const checksumFile = (path: string) => call<{ size: number; crc32: string; sha256: string }>('checksum_file', { path })

/* ---------------- 配置 ---------------- */

export const loadSettings = () => call<AppSettings>('load_settings')
export const saveSettings = (settings: AppSettings) => call<void>('save_settings', { settings })
export const loadChips = () => call<ChipsFile>('load_chips')
export const saveChips = (chips: ChipsFile) => call<void>('save_chips', { chips })
export const chipsPath = () => call<string>('chips_path')
export const exportCommand = (commands: string[]) => call<string>('export_command', { commands })
export const readTextFile = (path: string) => call<string>('read_text_file', { path })

/* ---------------- 事件 ---------------- */

type Ev = (payload: never) => void

function sub<T>(name: string, handler: (p: T) => void): Promise<UnlistenFn> {
  if (!isTauri) return mock.subscribe(name, handler)
  return listen<T>(name, (e) => handler(e.payload))
}

export const onLog = (h: (p: LogEvent) => void) => sub('openocd://log', h)
export const onProgress = (h: (p: ProgressEvent) => void) => sub('openocd://progress', h)
export const onState = (h: (p: BackendStateEvent) => void) => sub('openocd://state', h)

/* ---------------- 窗口 ---------------- */

export async function windowControl(action: 'minimize' | 'maximize' | 'close'): Promise<void> {
  if (!isTauri) return
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  const w = getCurrentWindow()
  if (action === 'minimize') await w.minimize()
  else if (action === 'maximize') await w.toggleMaximize()
  else await w.close()
}

export async function pickOpenFiles(filters?: { name: string; extensions: string[] }[]): Promise<string[]> {
  if (!isTauri) return ['/demo/firmware/app.bin']
  const { open } = await import('@tauri-apps/plugin-dialog')
  const r = await open({ multiple: true, filters })
  if (!r) return []
  return Array.isArray(r) ? r : [r]
}

export async function pickSaveFile(
  defaultPath: string,
  filters?: { name: string; extensions: string[] }[],
): Promise<string | null> {
  if (!isTauri) return defaultPath
  const { save } = await import('@tauri-apps/plugin-dialog')
  return (await save({ defaultPath, filters })) ?? null
}

export type { Ev }
