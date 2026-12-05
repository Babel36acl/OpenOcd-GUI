/**
 * 浏览器预览用的 mock 后端。
 * 只有不在 Tauri 里跑（`pnpm dev` 直接开浏览器）时才生效，
 * 让整套 UI 在没有硬件、没有 OpenOCD 的机器上也能完整走一遍。
 */
import type {
  AppSettings,
  ChipInfo,
  ChipsFile,
  CoreRegisters,
  FlashSector,
  ImageJob,
  LogEvent,
  MemoryReadResult,
  ProgramOptions,
  ProgressEvent,
  ScriptEntry,
  TclReply,
  UsbProbe,
} from './types'

type Handler = (p: unknown) => void
const listeners = new Map<string, Set<Handler>>()

export function subscribe<T>(name: string, h: (p: T) => void): Promise<() => void> {
  const set = listeners.get(name) ?? new Set<Handler>()
  set.add(h as Handler)
  listeners.set(name, set)
  return Promise.resolve(() => set.delete(h as Handler))
}

function emit<T>(name: string, payload: T) {
  for (const h of listeners.get(name) ?? []) h(payload)
}

function log(kind: LogEvent['kind'], text: string) {
  emit<LogEvent>('openocd://log', { kind, text, ts: Date.now() })
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

const DEMO_SECTORS: FlashSector[] = (() => {
  const out: FlashSector[] = []
  let idx = 0
  const push = (start: number, size: number) => {
    out.push({ index: idx++, start, end: start + size - 1, size, protected: idx === 0 })
  }
  for (let i = 0; i < 4; i++) push(0x08000000 + i * 0x4000, 0x4000)
  push(0x08010000, 0x10000)
  for (let i = 0; i < 7; i++) push(0x08020000 + i * 0x20000, 0x20000)
  return out
})()

const DEMO_CHIP: ChipInfo = {
  core: 'Cortex-M4 r0p1',
  idcode: '0x10076413',
  uid: '0x00350031 0x3233470F 0x30383433',
  flashSize: 1048576,
  banks: [{ index: 0, name: 'stm32f4x.flash', base: 0x08000000, size: 1048576, sectors: DEMO_SECTORS }],
  rdp: 'Level 0 · 未启用读保护',
  raw: 'flash info 0 (demo)',
  summary: {
    core: 'Cortex-M4 r0p1',
    cpuid: '0x410FC241',
    idcode: '0x10076413',
    family: 'STM32F4',
    targetCfg: 'target/stm32f4x.cfg',
    flashSize: 1048576,
  },
}

let connected = false
const demoImages: ImageJob[] = [
  {
    id: 'demo-1',
    path: 'D:/work/logger/build/bootloader.bin',
    name: 'bootloader.bin',
    baseAddress: 0x08000000,
    size: 18432,
    crc32: '0x8A31C4D2',
    sha256: '9f2c41b7…a3d1',
    enabled: true,
  },
  {
    id: 'demo-2',
    path: 'D:/work/logger/build/app.bin',
    name: 'app.bin',
    baseAddress: 0x08020000,
    size: 402816,
    crc32: '0x51BE07AA',
    sha256: 'c07e9b21…5f62',
    enabled: true,
  },
]

const DEMO_SCRIPTS: Record<string, ScriptEntry[]> = {
  interface: [
    'cmsis-dap.cfg',
    'cmsis-dap-v2.cfg',
    'stlink.cfg',
    'jlink.cfg',
    'ftdi.cfg',
    'ft232h.cfg',
  ].map((n) => ({ rel: `interface/${n}`, name: n })),
  target: [
    'stm32f1x.cfg',
    'stm32f4x.cfg',
    'stm32f7x.cfg',
    'stm32h7x.cfg',
    'stm32l4x.cfg',
    'nrf52.cfg',
    'nrf51.cfg',
    'rp2040.cfg',
    'esp32.cfg',
    'gd32f1x.cfg',
    'gd32f3x.cfg',
    'at91samdXX.cfg',
    'kinetis.cfg',
  ].map((n) => ({ rel: `target/${n}`, name: n })),
}

const DEMO_CHIPS: ChipsFile = {
  version: 1,
  families: [
    {
      id: 'stm32f4',
      name: 'STM32F4',
      vendor: 'ST',
      targetCfg: 'target/stm32f4x.cfg',
      flashBase: 0x08000000,
      idcodeAddr: 0xe0042000,
      idcodeMask: 0xfff,
      idcodeMatch: 0x413,
      cpuidPartNo: '0xC24',
      massErase: 'stm32f4x mass_erase 0',
      unlock: ['stm32f4x unlock 0'],
      protectOff: 'flash protect 0 0 last off',
      optionRead: 'stm32f4x options_read 0',
      optionWrite: 'stm32f4x options_write 0',
      rdpNote: '解除 RDP Level 1 会触发整片擦除，通常需复位或重新上电后生效。',
    },
    {
      id: 'stm32f1',
      name: 'STM32F1',
      vendor: 'ST',
      targetCfg: 'target/stm32f1x.cfg',
      flashBase: 0x08000000,
      idcodeAddr: 0xe0042000,
      idcodeMask: 0xfff,
      idcodeMatch: 0x410,
      cpuidPartNo: '0xC23',
      massErase: 'stm32f1x mass_erase 0',
      unlock: ['stm32f1x unlock 0'],
      protectOff: 'flash protect 0 0 last off',
      optionRead: 'stm32f1x options_read 0',
      optionWrite: 'stm32f1x options_write 0',
      rdpNote: '解除读保护会触发整片擦除。',
    },
  ],
}

export const DEMO_SETTINGS: AppSettings = {
  seedHex: '#00696E',
  mode: 'dark',
  openocdPath: null,
  scriptsRoot: null,
  wallpaper: null,
  wallpaperOpacity: 0.35,
  railExpanded: false,
  paneWidth: 380,
  consoleOpen: false,
  macros: [
    { id: 'm1', name: '读取 UID', command: 'mdw 0x1FFF7A10 3', confirm: false },
    { id: 'm2', name: '清空尾扇区', command: 'flash erase_sector 0 11 11', confirm: true },
    { id: 'm3', name: '从 APP 启动', command: 'mww 0xE000ED08 0x08020000; reset run', confirm: false },
  ],
}

export async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  await sleep(80)
  switch (cmd) {
    case 'scan_usb_probes':
      return [
        {
          bus: '001',
          address: 12,
          vid: 0x0d28,
          pid: 0x0204,
          vendor: 'ARM',
          product: 'DAPLink CMSIS-DAP',
          serial: 'LU_2024_00A1B2C3',
          kind: 'cmsis-dap',
          label: 'DAPLink CMSIS-DAP · LU_2024_00A1B2C3',
        },
        {
          bus: '001',
          address: 15,
          vid: 0x0483,
          pid: 0x374b,
          vendor: 'STMicroelectronics',
          product: 'STM32 ST-LINK CLI v3',
          serial: '0668FF3032334B43',
          kind: 'stlink',
          label: 'ST-Link V2-1 · 0668FF3032334B43',
        },
      ] as T
    case 'detect_env':
      return {
        openocdPath: 'C:/tools/openocd/bin/openocd.exe',
        openocdVersion: 'Open On-Chip Debugger 0.12.0 (xPack, demo)',
        scriptsRoot: 'C:/tools/openocd/share/openocd/scripts',
        configSource: 'demo',
      } as T
    case 'list_scripts': {
      const kind = (args?.kind as string) ?? 'target'
      return (DEMO_SCRIPTS[kind] ?? []) as T
    }
    case 'connect_target':
    case 'blind_probe': {
      connected = true
      log('cmd', '> reset init')
      log('stdout', 'Info : [stm32f4x.cfg] clock 168 MHz, adapter speed 4000 kHz')
      log('stdout', 'Info : stm32f4x.cpu: hardware has 6 breakpoints, 4 watchpoints')
      emit('openocd://state', { state: 'connected', summary: DEMO_CHIP.summary })
      return DEMO_CHIP as T
    }
    case 'disconnect_target':
      connected = false
      emit('openocd://state', { state: 'idle' })
      log('info', '连接已断开，OpenOCD 已 shutdown')
      return undefined as T
    case 'read_chip_info':
      return DEMO_CHIP as T
    case 'tcl': {
      const c = String(args?.command ?? '')
      log('cmd', '> ' + c)
      await sleep(120)
      const out = c.startsWith('mdw')
        ? '0x20000000: 20003000 08000A41 00000000 00000000'
        : c.includes('flash banks')
          ? '#0 : stm32f4x.flash (stm32f4x) at 0x08000000, size 0x00100000, buswidth 0, chipwidth 0'
          : 'demo: command accepted'
      log('stdout', out)
      return { ok: true, output: out, error: null, durationMs: 120 } as T
    }
    case 'inspect_images': {
      const paths = (args?.paths as string[]) ?? []
      return paths.map((p, i) => ({
        id: `img-${Date.now()}-${i}`,
        path: p,
        name: p.split(/[\\/]/).pop() ?? p,
        baseAddress: p.toLowerCase().endsWith('.bin') ? 0x08000000 : null,
        size: 40960 + i * 7919,
        crc32: '0x' + ((0x8a31c4d2 + i * 0x1011) >>> 0).toString(16).toUpperCase().padStart(8, '0'),
        sha256: '9f2c41b7c5e0' + '…' + 'a3d1',
        enabled: true,
      })) as T
    }
    case 'program_images': {
      const images = (args?.images as ImageJob[]) ?? []
      const opts = args?.opts as ProgramOptions
      const total = images.reduce((a, b) => a + b.size, 0) || 1
      log('cmd', '> program ' + images.map((i) => `${i.path} ${i.baseAddress != null ? '0x' + i.baseAddress.toString(16) : ''}`).join('; '))
      for (let p = 0; p <= 100; p += 4) {
        await sleep(55)
        emit<ProgressEvent>('openocd://progress', {
          stage: p < 12 ? 'erase' : 'program',
          percent: p,
          bytesDone: Math.round((total * p) / 100),
          bytesTotal: total,
          kbps: 118 + Math.round(Math.sin(p / 7) * 26),
          label: p < 12 ? '正在擦除目标扇区' : '正在写入 Flash',
        })
      }
      if (opts?.verify) {
        await sleep(260)
        emit<ProgressEvent>('openocd://progress', {
          stage: 'verify',
          percent: 100,
          bytesDone: total,
          bytesTotal: total,
          kbps: 0,
          label: '校验通过',
        })
      }
      log('stdout', '** Programming Finished **')
      log('stdout', '** Verified OK **')
      if (opts?.resetAfter) log('stdout', '** Resetting Target **')
      return undefined as T
    }
    case 'verify_image': {
      log('cmd', '> verify_image ' + String(args?.path ?? ''))
      await sleep(420)
      return 'Verified OK — 0x8A31C4D2 匹配'.toString() as T
    }
    case 'erase_sectors': {
      log('cmd', `> flash erase_sector ${args?.bank} ${(args?.sectors as number[])?.join(' ')}`)
      await sleep(380)
      log('stdout', 'Erased sectors OK')
      return undefined as T
    }
    case 'erase_address':
      log('cmd', `> flash erase_address 0x${Number(args?.start).toString(16)} ${args?.length}`)
      await sleep(320)
      return undefined as T
    case 'mass_erase':
      log('cmd', '> stm32f4x mass_erase 0')
      await sleep(650)
      log('stdout', 'Mass erase complete. 1048576 bytes erased')
      return undefined as T
    case 'unlock_flash':
      log('cmd', '> stm32f4x unlock 0')
      await sleep(700)
      return 'RDP 已解除（Level 0）。整片 Flash 已按芯片规则擦除，请重新上电确认。' as T
    case 'recover_brick':
      log('cmd', '> adapter speed 100')
      log('cmd', '> reset_config srst_only srst_nogate connect_assert_srst')
      await sleep(900)
      emit('openocd://state', { state: 'connected', summary: DEMO_CHIP.summary })
      return DEMO_CHIP as T
    case 'read_option_bytes':
      log('cmd', '> stm32f4x options_read 0')
      await sleep(220)
      return 'Option bytes:\n  RDP   : 0xAA (Level 0, no protection)\n  BOR   : 0x03 (Level 3)\n  WDG_SW: 1\n  nRST_STOP: 1\n  nRST_STDBY: 1' as T
    case 'write_option_bytes':
      log('cmd', '> stm32f4x options_write 0 ' + String(args?.value ?? ''))
      await sleep(320)
      return 'Option bytes written; reset required.' as T
    case 'dump_image': {
      const req = args?.req as { path: string }
      log('cmd', `> dump_image "${req.path}" 0x08000000 0x100000`)
      for (let p = 0; p <= 100; p += 10) {
        await sleep(70)
        emit<ProgressEvent>('openocd://progress', {
          stage: 'dump',
          percent: p,
          bytesDone: 1048576 * (p / 100),
          bytesTotal: 1048576,
          kbps: 240,
          label: '正在回读 Flash',
        })
      }
      return req.path as T
    }
    case 'target_action':
      log('cmd', '> ' + String(args?.action ?? '').replace('_', ' '))
      await sleep(120)
      return 'target state: halted' as T
    case 'read_memory': {
      const address = Number(args?.address ?? 0)
      const length = Number(args?.length ?? 64)
      const data: number[] = []
      let seed = address >>> 4
      for (let i = 0; i < length; i++) {
        seed = (seed * 1103515245 + 12345) & 0x7fffffff
        data.push((seed >>> 8) & 0xff)
      }
      return { address, data, width: Number(args?.width ?? 8) } as T
    }
    case 'write_memory':
      log('cmd', `> mww 0x${Number(args?.address).toString(16)} 0x${Number(args?.value).toString(16)}`)
      return undefined as T
    case 'read_registers':
      return {
        sp: '0x2001FFE0',
        pc: '0x08001A4C',
        lr: '0x08000B21',
        xpsr: '0x21000000',
        cfsr: '0x00000000',
        hfsr: '0x00000000',
      } as T
    case 'checksum_file':
      return { size: 402816, crc32: '0x51BE07AA', sha256: 'c07e9b21…5f62' } as T
    case 'load_settings':
      return JSON.parse(localStorage.getItem('oos.settings') ?? 'null') ?? DEMO_SETTINGS as T
    case 'save_settings':
      localStorage.setItem('oos.settings', JSON.stringify(args?.settings))
      return undefined as T
    case 'load_chips':
      return DEMO_CHIPS as T
    case 'save_chips':
      return undefined as T
    case 'chips_path':
      return 'C:/Users/A1165/AppData/Roaming/OpenOCD Studio/chips.json' as T
    case 'export_command':
      return ((args?.commands as string[]) ?? []).join('\n') as T
    case 'read_text_file':
      return JSON.stringify(DEMO_CHIPS, null, 2) as T
    default:
      throw new Error(`mock: 未实现的命令 ${cmd}`)
  }
}

export const demoConnected = () => connected
