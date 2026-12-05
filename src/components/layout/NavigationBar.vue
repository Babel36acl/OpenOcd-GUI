<script setup lang="ts">
import Icon from '@/components/common/Icon.vue'
import { useUiStore, type ViewId } from '@/stores/ui'

const ui = useUiStore()
const items: { id: ViewId; icon: string; label: string }[] = [
  { id: 'overview', icon: 'overview', label: '概览' },
  { id: 'erase', icon: 'erase', label: '擦除' },
  { id: 'inspect', icon: 'memory', label: '速查' },
  { id: 'settings', icon: 'settings', label: '设置' },
]
</script>

<template>
  <nav class="navbar" aria-label="主导航">
    <button
      v-for="it in items"
      :key="it.id"
      class="nav-item"
      :class="{ active: ui.view === it.id }"
      @click="ui.setView(it.id)"
    >
      <span class="pill"><Icon :name="it.icon" :size="22" /></span>
      <span class="label">{{ it.label }}</span>
    </button>
    <button class="nav-item" :class="{ active: ui.consoleOpen }" @click="ui.consoleOpen = !ui.consoleOpen">
      <span class="pill"><Icon name="terminal" :size="22" /></span>
      <span class="label">终端</span>
    </button>
  </nav>
</template>

<style scoped>
.navbar {
  height: 76px;
  flex: none;
  display: flex;
  align-items: stretch;
  justify-content: space-around;
  padding: 8px 4px 10px;
  background: color-mix(in srgb, var(--md-sys-color-surface-container) 94%, transparent);
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 50%, transparent);
  z-index: 30;
}
.nav-item {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  color: var(--md-sys-color-on-surface-variant);
  min-width: 0;
}
.pill {
  width: 56px;
  height: 30px;
  border-radius: 9999px;
  display: grid;
  place-items: center;
  transition: background-color 200ms var(--md-sys-motion-spring);
}
.nav-item.active .pill {
  background: var(--md-sys-color-secondary-container);
}
.nav-item.active {
  color: var(--md-sys-color-on-secondary-container);
}
.label {
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.3px;
}
</style>
