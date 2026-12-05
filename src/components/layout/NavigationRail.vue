<script setup lang="ts">
import { computed } from 'vue'
import Icon from '@/components/common/Icon.vue'
import { useUiStore, type ViewId } from '@/stores/ui'
import { useSettingsStore } from '@/stores/settings'
import { useConsoleStore } from '@/stores/console'

const ui = useUiStore()
const settings = useSettingsStore()
const consoleStore = useConsoleStore()

const items: { id: ViewId; icon: string; label: string }[] = [
  { id: 'overview', icon: 'overview', label: '概览烧录' },
  { id: 'erase', icon: 'erase', label: '擦除救砖' },
  { id: 'inspect', icon: 'memory', label: '内存速查' },
  { id: 'settings', icon: 'settings', label: '宏与设置' },
]

const expanded = computed(() => ui.railExpanded)
</script>

<template>
  <nav class="rail" :class="{ 'rail--expanded': expanded }" aria-label="主导航">
    <button class="rail-menu icon-btn" :title="expanded ? '收起导航' : '展开导航'" @click="ui.toggleRail()">
      <Icon name="menu" :size="20" />
    </button>

    <div class="destinations">
      <button
        v-for="it in items"
        :key="it.id"
        class="dest"
        :class="{ 'dest--active': ui.view === it.id }"
        :title="it.label"
        @click="ui.setView(it.id)"
      >
        <span class="indicator" aria-hidden="true" />
        <span class="dest-icon"><Icon :name="it.icon" :size="22" /></span>
        <span class="dest-label">{{ it.label }}</span>
      </button>
    </div>

    <div class="rail-foot">
      <button
        class="dest dest--foot"
        :class="{ 'dest--active': ui.consoleOpen }"
        title="Tcl 控制台"
        @click="ui.consoleOpen = !ui.consoleOpen"
      >
        <span class="indicator" aria-hidden="true" />
        <span class="dest-icon">
          <Icon name="terminal" :size="22" />
          <span v-if="consoleStore.errorCount" class="badge">{{ Math.min(consoleStore.errorCount, 99) }}</span>
        </span>
        <span class="dest-label">Tcl 控制台</span>
      </button>
      <button
        class="dest dest--foot"
        :title="settings.resolvedMode === 'dark' ? '切换到浅色' : '切换到深色'"
        @click="settings.setMode(settings.resolvedMode === 'dark' ? 'light' : 'dark')"
      >
        <span class="indicator" aria-hidden="true" />
        <span class="dest-icon">
          <Icon :name="settings.resolvedMode === 'dark' ? 'sun' : 'moon'" :size="22" />
        </span>
        <span class="dest-label">{{ settings.resolvedMode === 'dark' ? '浅色模式' : '深色模式' }}</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
.rail {
  width: 80px;
  flex: none;
  display: flex;
  flex-direction: column;
  align-items: stretch;
  padding: 12px 10px;
  gap: 8px;
  background: color-mix(in srgb, var(--md-sys-color-surface-container-low) 72%, transparent);
  border-right: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 40%, transparent);
  transition: width 260ms var(--md-sys-motion-spring);
  overflow: hidden;
  z-index: 10;
}
.rail--expanded {
  width: 232px;
}
.rail-menu {
  align-self: flex-start;
  margin-bottom: 8px;
  flex: none;
}
.destinations {
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: 1;
  min-height: 0;
}
.dest {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  height: 64px;
  border-radius: 18px;
  color: var(--md-sys-color-on-surface-variant);
  transition: color 160ms, background-color 160ms;
  flex: none;
  padding: 0 6px;
}
.rail--expanded .dest {
  flex-direction: row;
  justify-content: flex-start;
  gap: 14px;
  height: 56px;
  padding: 0 14px 0 10px;
}
.dest:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 6%, transparent);
  color: var(--md-sys-color-on-surface);
}
.dest--active {
  color: var(--md-sys-color-on-secondary-container);
}
.indicator {
  position: absolute;
  top: 8px;
  left: 50%;
  transform: translateX(-50%);
  width: 32px;
  height: 32px;
  border-radius: 9999px;
  background: transparent;
  transition: background-color 200ms var(--md-sys-motion-spring), width 220ms var(--md-sys-motion-spring);
}
.rail--expanded .indicator {
  left: 10px;
  top: 50%;
  transform: translateY(-50%);
}
.dest--active .indicator {
  background: var(--md-sys-color-secondary-container);
}
.rail--expanded .dest--active .indicator {
  width: calc(100% - 20px);
  border-radius: 14px;
}
.dest-icon {
  position: relative;
  z-index: 1;
  height: 24px;
  display: grid;
  place-items: center;
}
.dest-label {
  position: relative;
  z-index: 1;
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.3px;
  white-space: nowrap;
  opacity: 0;
  width: 0;
  overflow: hidden;
}
.rail--expanded .dest-label {
  opacity: 1;
  width: auto;
  font-size: 13px;
}
.rail:not(.rail--expanded) .dest-label {
  opacity: 1;
  width: auto;
  font-size: 10px;
  max-width: 100%;
}
.rail-foot {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding-top: 8px;
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 45%, transparent);
}
.badge {
  position: absolute;
  top: -5px;
  right: -8px;
  min-width: 16px;
  height: 16px;
  padding: 0 4px;
  border-radius: 9999px;
  background: var(--md-sys-color-error);
  color: var(--md-sys-color-on-error);
  font-size: 9px;
  font-weight: 700;
  display: grid;
  place-items: center;
}
</style>
