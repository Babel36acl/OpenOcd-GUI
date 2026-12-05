import { defineStore } from 'pinia'
import { applyMonet } from '@/theme/monet'
import { DEFAULT_SEED } from '@/theme/presets'
import type { AppSettings, ChipsFile, EnvInfo, MacroDef } from '@/api/types'
import * as api from '@/api/tauri'

const LS_KEY = 'openocd-studio.settings'

let persistTimer: number | null = null

interface Cached {
  seedHex: string
  mode: 'light' | 'dark' | 'system'
  railExpanded: boolean
  paneWidth: number
  consoleOpen: boolean
}

function readCache(): Partial<Cached> {
  try {
    return JSON.parse(localStorage.getItem(LS_KEY) ?? '{}') as Partial<Cached>
  } catch {
    return {}
  }
}

function systemMode(): 'light' | 'dark' {
  return window.matchMedia?.('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
}

export const useSettingsStore = defineStore('settings', {
  state: () => {
    const cached = readCache()
    return {
      loaded: false,
      seedHex: cached.seedHex ?? DEFAULT_SEED,
      mode: cached.mode ?? 'dark',
      openocdPath: null as string | null,
      scriptsRoot: null as string | null,
      wallpaper: null as string | null,
      wallpaperOpacity: 0.35,
      railExpanded: cached.railExpanded ?? false,
      paneWidth: cached.paneWidth ?? 380,
      consoleOpen: cached.consoleOpen ?? false,
      macros: [] as MacroDef[],
      chips: null as ChipsFile | null,
      chipsFile: '',
      env: null as EnvInfo | null,
      detecting: false,
    }
  },
  getters: {
    resolvedMode(s): 'light' | 'dark' {
      return s.mode === 'system' ? systemMode() : s.mode
    },
  },
  actions: {
    applyTheme() {
      applyMonet(this.seedHex, this.resolvedMode)
    },
    setSeed(hex: string) {
      this.seedHex = hex
      this.applyTheme()
      void this.persist()
    },
    setMode(mode: 'light' | 'dark' | 'system') {
      this.mode = mode
      this.applyTheme()
      void this.persist()
    },
    async bootstrap() {
      this.applyTheme()
      const media = window.matchMedia('(prefers-color-scheme: dark)')
      media.addEventListener?.('change', () => {
        if (this.mode === 'system') this.applyTheme()
      })
      try {
        const s = await api.loadSettings()
        this.hydrate(s)
        const chips = await api.loadChips()
        this.chips = chips
        this.chipsFile = await api.chipsPath()
      } catch (e) {
        console.warn('settings bootstrap failed', e)
      }
      this.loaded = true
    },
    hydrate(s: AppSettings) {
      this.seedHex = s.seedHex || DEFAULT_SEED
      this.mode = s.mode ?? 'dark'
      this.openocdPath = s.openocdPath
      this.scriptsRoot = s.scriptsRoot
      this.wallpaper = s.wallpaper
      this.wallpaperOpacity = s.wallpaperOpacity ?? 0.35
      this.railExpanded = s.railExpanded ?? false
      this.paneWidth = s.paneWidth ?? 380
      this.consoleOpen = s.consoleOpen ?? false
      this.macros = s.macros ?? []
      this.applyTheme()
    },
    snapshot(): AppSettings {
      return {
        seedHex: this.seedHex,
        mode: this.mode,
        openocdPath: this.openocdPath,
        scriptsRoot: this.scriptsRoot,
        wallpaper: this.wallpaper,
        wallpaperOpacity: this.wallpaperOpacity,
        railExpanded: this.railExpanded,
        paneWidth: this.paneWidth,
        consoleOpen: this.consoleOpen,
        macros: this.macros,
      }
    },
    async persist() {
      const s = this.snapshot()
      localStorage.setItem(
        LS_KEY,
        JSON.stringify({
          seedHex: s.seedHex,
          mode: s.mode,
          railExpanded: s.railExpanded,
          paneWidth: s.paneWidth,
          consoleOpen: s.consoleOpen,
        } satisfies Cached),
      )
      // 拖拽分隔条时不要每像素写一次盘
      if (persistTimer) window.clearTimeout(persistTimer)
      persistTimer = window.setTimeout(() => {
        void api.saveSettings(s).catch((e) => console.warn('save settings failed', e))
      }, 300)
    },
    async detect() {
      this.detecting = true
      try {
        this.env = await api.detectEnv(this.openocdPath)
        if (this.env.openocdPath) this.openocdPath = this.env.openocdPath
        if (this.env.scriptsRoot) this.scriptsRoot = this.env.scriptsRoot
        return this.env
      } finally {
        this.detecting = false
      }
    },
    async setOpenocdPath(path: string | null) {
      this.openocdPath = path
      await this.detect()
      await this.persist()
    },
    async setScriptsRoot(path: string | null) {
      this.scriptsRoot = path
      await this.persist()
    },
    async saveChips(chips: ChipsFile) {
      await api.saveChips(chips)
      this.chips = chips
    },
    upsertMacro(m: MacroDef) {
      const i = this.macros.findIndex((x) => x.id === m.id)
      if (i >= 0) this.macros[i] = m
      else this.macros.push(m)
      void this.persist()
    },
    removeMacro(id: string) {
      this.macros = this.macros.filter((m) => m.id !== id)
      void this.persist()
    },
  },
})
