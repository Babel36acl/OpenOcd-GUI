import {
  argbFromHex,
  hexFromArgb,
  themeFromSourceColor,
  type Theme,
} from '@material/material-color-utilities'

export type ColorMode = 'light' | 'dark'

const toKebab = (s: string) => s.replace(/[A-Z]/g, (m) => '-' + m.toLowerCase())

const SURFACE_ROLES: Record<ColorMode, Record<string, number>> = {
  light: {
    'surface-dim': 87,
    'surface': 98,
    'surface-bright': 98,
    'surface-container-lowest': 100,
    'surface-container-low': 96,
    'surface-container': 94,
    'surface-container-high': 92,
    'surface-container-highest': 90,
    'on-surface': 10,
    'on-surface-variant': 30,
    'outline': 50,
    'outline-variant': 80,
    'inverse-surface': 20,
    'inverse-on-surface': 95,
    'surface-tint': 40,
  },
  dark: {
    'surface-dim': 6,
    'surface': 6,
    'surface-bright': 24,
    'surface-container-lowest': 4,
    'surface-container-low': 10,
    'surface-container': 12,
    'surface-container-high': 17,
    'surface-container-highest': 22,
    'on-surface': 90,
    'on-surface-variant': 80,
    'outline': 60,
    'outline-variant': 30,
    'inverse-surface': 90,
    'inverse-on-surface': 20,
    'surface-tint': 80,
  },
}

let currentTheme: Theme | null = null
let currentSeed = ''
let currentMode: ColorMode = 'light'

/** 把种子色展开成完整的 --md-sys-color-* 变量，挂到 :root 上 */
export function applyMonet(seedHex: string, mode: ColorMode): void {
  const root = document.documentElement
  const theme = themeFromSourceColor(argbFromHex(seedHex))
  currentTheme = theme
  currentSeed = seedHex
  currentMode = mode

  const scheme = mode === 'light' ? theme.schemes.light : theme.schemes.dark
  const json = scheme.toJSON() as Record<string, number>

  for (const [key, argb] of Object.entries(json)) {
    if (typeof argb !== 'number') continue
    root.style.setProperty(`--md-sys-color-${toKebab(key)}`, hexFromArgb(argb))
  }

  // surface 层级与描边：直接取自中性色板，保证五级色阶严格单调
  const neutral = theme.palettes.neutral
  const neutralVariant = theme.palettes.neutralVariant
  for (const [role, tone] of Object.entries(SURFACE_ROLES[mode])) {
    const usesVariant =
      role === 'on-surface-variant' || role === 'outline' || role === 'outline-variant'
    const argb = (usesVariant ? neutralVariant : neutral).tone(tone)
    root.style.setProperty(`--md-sys-color-${role}`, hexFromArgb(argb))
  }

  // 液态玻璃 / 底布光晕的派生变量
  const primary = scheme.primary
  const tertiary = scheme.tertiary
  root.style.setProperty('--glass-tint', hexFromArgb(primary))
  root.style.setProperty('--glass-glow-a', hexFromArgb(tertiary))
  root.style.setProperty('--glass-glow-b', hexFromArgb(theme.palettes.primary.tone(mode === 'light' ? 80 : 40)))
  root.style.setProperty('--scrim', mode === 'light' ? 'rgba(20, 18, 24, .42)' : 'rgba(0, 0, 0, .62)')

  root.dataset.theme = mode
  root.style.colorScheme = mode
  document.body.classList.toggle('is-dark', mode === 'dark')
}

export function getCurrentTheme(): Theme | null {
  return currentTheme
}

export function getSeedHex(): string {
  return currentSeed
}

export function getMode(): ColorMode {
  return currentMode
}
