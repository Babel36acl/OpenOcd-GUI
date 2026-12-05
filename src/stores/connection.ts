import { defineStore } from 'pinia'
import type {
  ChipInfo,
  ConnectConfig,
  LinkState,
  ScriptEntry,
  UsbProbe,
} from '@/api/types'
import * as api from '@/api/tauri'
import { useConsoleStore } from './console'
import { useSettingsStore } from './settings'
import { useUiStore } from './ui'

const DEFAULT_CFG: ConnectConfig = {
  interfaceScript: 'interface/cmsis-dap.cfg',
  targetScript: null,
  transport: 'swd',
  serial: null,
  dapBackend: 'auto',
  speedKhz: 4000,
  reset: 'normal',
  extraConfig: [],
  scriptsRoot: null,
  openocdPath: null,
}

export const useConnectionStore = defineStore('connection', {
  state: () => ({
    probes: [] as UsbProbe[],
    scanning: false,
    interfaceScripts: [] as ScriptEntry[],
    targetScripts: [] as ScriptEntry[],
    loadingScripts: false,
    cfg: { ...DEFAULT_CFG } as ConnectConfig,
    linkState: 'idle' as LinkState,
    chip: null as ChipInfo | null,
    connecting: false,
    error: null as string | null,
    /** 盲测推断出的家族，提示换 target.cfg */
    suggestedTarget: null as string | null,
    coreState: 'unknown' as string,
  }),
  getters: {
    connected: (s) => s.linkState === 'connected',
    busy: (s) => s.connecting,
    summary: (s) => s.chip?.summary ?? null,
    flashBanks: (s) => s.chip?.banks ?? [],
    flashBase(): number {
      return this.flashBanks[0]?.base ?? 0x08000000
    },
    flashSize(): number {
      return this.chip?.flashSize ?? this.flashBanks.reduce((a, b) => a + b.size, 0)
    },
    selectedProbe: (s) =>
      s.probes.find((p) => p.serial && p.serial === s.cfg.serial) ?? null,
  },
  actions: {
    async scanProbes() {
      this.scanning = true
      try {
        this.probes = await api.scanUsb()
        if (!this.cfg.serial && this.probes.length === 1) {
          this.cfg.serial = this.probes[0].serial
          this.cfg.interfaceScript = guessInterface(this.probes[0])
        }
      } catch (e) {
        this.error = String(e)
      } finally {
        this.scanning = false
      }
    },
    async loadScripts() {
      const settings = useSettingsStore()
      this.loadingScripts = true
      try {
        const root = settings.scriptsRoot
        const [ifaces, targets] = await Promise.all([
          api.listScripts(root, 'interface'),
          api.listScripts(root, 'target'),
        ])
        this.interfaceScripts = ifaces
        this.targetScripts = targets
        if (ifaces.length && !ifaces.some((s) => s.rel === this.cfg.interfaceScript)) {
          const preferred = ifaces.find((s) => s.rel.endsWith('cmsis-dap.cfg')) ?? ifaces[0]
          this.cfg.interfaceScript = preferred.rel
        }
      } catch (e) {
        this.error = String(e)
      } finally {
        this.loadingScripts = false
      }
    },
    async init() {
      const settings = useSettingsStore()
      if (!settings.env) await settings.detect().catch(() => null)
      this.cfg.openocdPath = settings.openocdPath
      this.cfg.scriptsRoot = settings.scriptsRoot
      await Promise.all([this.scanProbes(), this.loadScripts()])
    },
    patchCfg(p: Partial<ConnectConfig>) {
      this.cfg = { ...this.cfg, ...p }
    },
    selectProbe(p: UsbProbe | null) {
      if (!p) {
        this.cfg.serial = null
        return
      }
      this.cfg.serial = p.serial
      const iface = guessInterface(p)
      if (iface && this.interfaceScripts.some((s) => s.rel === iface)) {
        this.cfg.interfaceScript = iface
      } else if (!this.interfaceScripts.length) {
        this.cfg.interfaceScript = iface
      }
    },
    async connect() {
      const settings = useSettingsStore()
      const ui = useUiStore()
      const consoleStore = useConsoleStore()
      this.connecting = true
      this.error = null
      this.suggestedTarget = null
      this.linkState = 'connecting'
      try {
        const cfg: ConnectConfig = {
          ...this.cfg,
          openocdPath: settings.openocdPath,
          scriptsRoot: settings.scriptsRoot,
        }
        const chip = cfg.targetScript
          ? await api.connectTarget(cfg)
          : await api.blindProbe(cfg)
        this.chip = chip
        this.linkState = 'connected'
        if (!cfg.targetScript && chip.summary.targetCfg) {
          this.suggestedTarget = chip.summary.targetCfg
        }
        ui.toast(
          cfg.targetScript ? '已连接目标' : '盲测探测完成',
          'success',
          chip.summary.family ? `${chip.summary.family} · ${chip.summary.core ?? ''}` : undefined,
        )
        consoleStore.push('info', `已连接：${chip.summary.core ?? 'unknown'}`)
      } catch (e) {
        this.linkState = 'error'
        this.error = String(e)
        ui.toast('连接失败', 'error', String(e))
      } finally {
        this.connecting = false
      }
    },
    async disconnect() {
      try {
        await api.disconnectTarget()
      } catch {
        /* 已断开也当成功 */
      }
      this.linkState = 'idle'
      this.chip = null
      this.suggestedTarget = null
      this.coreState = 'unknown'
    },
    async refresh() {
      if (!this.connected) return
      try {
        this.chip = await api.readChipInfo()
      } catch (e) {
        this.error = String(e)
      }
    },
    async applySuggestedTarget() {
      if (!this.suggestedTarget) return
      this.cfg.targetScript = this.suggestedTarget
      await this.disconnect()
      await this.connect()
    },
  },
})

function guessInterface(p: UsbProbe): string {
  switch (p.kind) {
    case 'stlink':
      return 'interface/stlink.cfg'
    case 'jlink':
      return 'interface/jlink.cfg'
    case 'ftdi':
      return 'interface/ftdi/ft232h.cfg'
    case 'cmsis-dap':
    default:
      return 'interface/cmsis-dap.cfg'
  }
}
