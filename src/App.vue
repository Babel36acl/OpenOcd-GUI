<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import TitleBar from '@/components/layout/TitleBar.vue'
import NavigationRail from '@/components/layout/NavigationRail.vue'
import NavigationBar from '@/components/layout/NavigationBar.vue'
import SupportingPane from '@/components/layout/SupportingPane.vue'
import PaneSplitter from '@/components/layout/PaneSplitter.vue'
import OverviewView from '@/views/OverviewView.vue'
import EraseView from '@/views/EraseView.vue'
import InspectView from '@/views/InspectView.vue'
import SettingsView from '@/views/SettingsView.vue'
import ActionDock from '@/components/glass/ActionDock.vue'
import TclConsole from '@/components/console/TclConsole.vue'
import ToastHost from '@/components/common/ToastHost.vue'
import { useUiStore } from '@/stores/ui'
import { useSettingsStore } from '@/stores/settings'
import { useConnectionStore } from '@/stores/connection'
import { useFlashStore } from '@/stores/flash'
import { useConsoleStore } from '@/stores/console'
import * as api from '@/api/tauri'
import { convertFileSrc } from '@tauri-apps/api/core'
import type { BackendStateEvent, ProgressEvent } from '@/api/types'

const ui = useUiStore()
const settings = useSettingsStore()
const conn = useConnectionStore()
const flash = useFlashStore()
const cs = useConsoleStore()

const compactSheet = ref(false)
const unlisteners: (() => void)[] = []

const views = {
  overview: OverviewView,
  erase: EraseView,
  inspect: InspectView,
  settings: SettingsView,
}
const viewComponent = computed(() => views[ui.view])

const wallpaperUrl = ref('')

async function resolveWallpaper() {
  const p = settings.wallpaper
  if (!p) {
    wallpaperUrl.value = ''
    return
  }
  if (p.startsWith('data:') || p.startsWith('http')) {
    wallpaperUrl.value = p
    return
  }
  if (api.isTauri) {
    try {
      wallpaperUrl.value = convertFileSrc(p)
      return
    } catch {
      /* 退回原路径 */
    }
  }
  wallpaperUrl.value = p
}

watch(() => settings.wallpaper, () => void resolveWallpaper(), { immediate: true })

const wallpaperStyle = computed(() => {
  if (!wallpaperUrl.value) return {}
  return {
    backgroundImage: `url("${wallpaperUrl.value}")`,
    opacity: String(settings.wallpaperOpacity),
  }
})

const scrimOpacity = computed(() => 1 - settings.wallpaperOpacity * 0.9)

function onResize() {
  ui.setWidth(window.innerWidth)
}

async function onPill() {
  ui.setView('overview')
  if (ui.isCompact) {
    compactSheet.value = true
    return
  }
  if (ui.hasSupportingPane && ui.paneCollapsed) ui.paneCollapsed = false
  if (conn.linkState === 'error' || !conn.connected) {
    ui.setView('overview')
  }
}

async function onDockDump() {
  ui.setView('inspect')
}

function onDockDanger() {
  ui.setView('erase')
}

async function onDockReset() {
  try {
    await api.targetAction('reset_run')
    ui.toast('已复位并运行', 'success')
  } catch (e) {
    ui.toast('复位失败', 'error', String(e))
  }
}

function onKey(e: KeyboardEvent) {
  const mod = e.ctrlKey || e.metaKey
  if (mod && e.key === '`') {
    e.preventDefault()
    ui.consoleOpen = !ui.consoleOpen
    return
  }
  if (mod && ['1', '2', '3', '4'].includes(e.key)) {
    e.preventDefault()
    const map = ['overview', 'erase', 'inspect', 'settings'] as const
    ui.setView(map[Number(e.key) - 1])
  }
}

let dropCleanup: (() => void) | null = null

async function setupTauriDragDrop() {
  if (!api.isTauri) return
  try {
    const { getCurrentWebview } = await import('@tauri-apps/api/webview')
    const un = await getCurrentWebview().onDragDropEvent(async (event) => {
      if (event.payload.type === 'over') flash.dragOver = true
      else if (event.payload.type === 'leave') flash.dragOver = false
      else if (event.payload.type === 'drop') {
        flash.dragOver = false
        const paths = event.payload.paths.filter((p) => /\.(elf|hex|bin|srec|ihex)$/i.test(p))
        if (paths.length) {
          ui.setView('overview')
          await flash.addPaths(paths)
        }
      }
    })
    dropCleanup = un
  } catch (e) {
    console.warn('drag drop unavailable', e)
  }
}

onMounted(async () => {
  onResize()
  window.addEventListener('resize', onResize)
  window.addEventListener('keydown', onKey)

  await settings.bootstrap()
  ui.railExpanded = settings.railExpanded
  ui.paneWidth = settings.paneWidth
  ui.consoleOpen = settings.consoleOpen

  unlisteners.push(await api.onLog((e) => cs.pushEvent(e)))
  unlisteners.push(
    await api.onProgress((p: ProgressEvent) => {
      flash.progress = p
    }),
  )
  unlisteners.push(
    await api.onState((s: BackendStateEvent) => {
      if (s.state === 'connected') {
        conn.linkState = 'connected'
      } else if (s.state === 'idle') {
        conn.linkState = 'idle'
      } else if (s.state === 'connecting') {
        conn.linkState = 'connecting'
      } else if (s.state === 'error') {
        conn.linkState = 'error'
        conn.error = s.message
      }
    }),
  )

  await conn.init()
  await setupTauriDragDrop()
})

onBeforeUnmount(() => {
  window.removeEventListener('resize', onResize)
  window.removeEventListener('keydown', onKey)
  unlisteners.forEach((u) => u())
  dropCleanup?.()
})

// 持久化布局偏好
watch(
  () => [ui.paneWidth, ui.railExpanded, ui.consoleOpen],
  () => {
    settings.paneWidth = ui.paneWidth
    settings.railExpanded = ui.railExpanded
    settings.consoleOpen = ui.consoleOpen
    void settings.persist()
  },
)
</script>

<template>
  <div class="app">
    <div class="ambient-canvas" aria-hidden="true" />
    <div v-if="settings.wallpaper" class="wallpaper-layer" :style="wallpaperStyle" aria-hidden="true" />
    <div v-if="settings.wallpaper" class="wallpaper-scrim" :style="{ opacity: scrimOpacity }" aria-hidden="true" />

    <div class="shell">
      <TitleBar @activate-pill="onPill" />

      <div class="body">
        <NavigationRail v-if="ui.showRail" />

        <template v-if="ui.hasSupportingPane">
          <SupportingPane
            v-show="!ui.paneCollapsed"
            class="supporting-host"
            :style="{ width: ui.paneWidth + 'px' }"
          />
          <PaneSplitter
            v-show="!ui.paneCollapsed"
            :width="ui.paneWidth"
            :collapsed="ui.paneCollapsed"
            @update:width="ui.paneWidth = $event"
            @collapse="ui.paneCollapsed = $event"
          />
        </template>

        <main class="main">
          <div class="view-scroll">
            <Transition name="view" mode="out-in">
              <component :is="viewComponent" :key="ui.view" />
            </Transition>
          </div>

          <ActionDock
            v-if="ui.view !== 'settings' && (!ui.isCompact || !ui.consoleOpen)"
            @dump="onDockDump"
            @danger="onDockDanger"
            @reset="onDockReset"
          />

          <Transition name="sheet">
            <TclConsole v-if="ui.consoleOpen && !ui.canPinSideSheet" mode="drawer" class="drawer" />
          </Transition>
        </main>

        <aside v-if="ui.canPinSideSheet && ui.consoleOpen" class="side-sheet">
          <TclConsole mode="sheet" />
        </aside>
      </div>

      <NavigationBar v-if="ui.isCompact" />
    </div>

    <!-- Compact：辅助栏变成 Bottom Sheet -->
    <Transition name="fade">
      <div v-if="compactSheet" class="sheet-scrim" @click="compactSheet = false" />
    </Transition>
    <Transition name="sheet">
      <div v-if="compactSheet" class="compact-sheet">
        <div class="grabber" />
        <div class="cs-head">
          <span class="ts-title-medium">探针与目标</span>
          <button class="icon-btn sm" @click="compactSheet = false">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none">
              <path d="M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
            </svg>
          </button>
        </div>
        <SupportingPane class="cs-body" />
      </div>
    </Transition>

    <ToastHost />
  </div>
</template>

<style scoped>
.app {
  position: relative;
  height: 100%;
  width: 100%;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.shell {
  position: relative;
  z-index: 1;
  height: 100%;
  display: flex;
  flex-direction: column;
  min-height: 0;
}
.body {
  flex: 1;
  display: flex;
  min-height: 0;
  min-width: 0;
}
.supporting-host {
  flex: none;
  min-width: 0;
}
.main {
  position: relative;
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  min-height: 0;
  background: color-mix(in srgb, var(--md-sys-color-surface) 55%, transparent);
}
.view-scroll {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 20px 24px;
  min-height: 0;
}
.side-sheet {
  width: 400px;
  flex: none;
  min-width: 0;
  border-left: 1px solid var(--md-sys-color-outline-variant);
  background: var(--md-sys-color-surface-container-lowest);
  display: flex;
  flex-direction: column;
}
.drawer {
  flex: none;
}
@media (max-width: 599px) {
  .drawer {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 46vh;
    z-index: 46;
  }
}
.sheet-scrim {
  position: fixed;
  inset: 0;
  z-index: 90;
  background: var(--scrim);
}
.compact-sheet {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 100;
  max-height: 88vh;
  display: flex;
  flex-direction: column;
  background: var(--md-sys-color-surface-container-low);
  border-radius: 24px 24px 0 0;
  box-shadow: var(--md-sys-elevation-3);
  overflow: hidden;
}
.grabber {
  width: 36px;
  height: 4px;
  border-radius: 9999px;
  background: var(--md-sys-color-outline-variant);
  margin: 8px auto 0;
  flex: none;
}
.cs-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 16px 8px;
  flex: none;
}
.cs-body {
  min-height: 0;
  flex: 1;
}
.view-enter-active,
.view-leave-active {
  transition: opacity 140ms ease, transform 200ms var(--md-sys-motion-spring);
}
.view-enter-from {
  opacity: 0;
  transform: translateY(6px);
}
.view-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}
.sheet-enter-active,
.sheet-leave-active {
  transition: transform 320ms var(--md-sys-motion-spring), opacity 200ms;
}
.sheet-enter-from,
.sheet-leave-to {
  transform: translateY(100%);
  opacity: 0;
}
@media (max-width: 599px) {
  .view-scroll {
    padding: 14px 16px;
  }
}
@media (max-width: 839px) {
  .side-sheet {
    display: none;
  }
}
</style>
