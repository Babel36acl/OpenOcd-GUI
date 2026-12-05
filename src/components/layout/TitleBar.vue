<script setup lang="ts">
import ProbePill from '@/components/glass/ProbePill.vue'
import { windowControl } from '@/api/tauri'

defineEmits<{ (e: 'activate-pill'): void }>()
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <div class="left" data-tauri-drag-region>
      <div class="logo" aria-hidden="true">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none">
          <path d="M4 12h4l2.2-5 3.6 10 2.2-5H20" stroke="currentColor" stroke-width="1.9"
            stroke-linecap="round" stroke-linejoin="round" />
          <circle cx="4" cy="12" r="1.6" fill="currentColor" />
          <circle cx="20" cy="12" r="1.6" fill="currentColor" />
        </svg>
      </div>
      <span class="brand">OpenOCD Studio</span>
      <span class="ver mono">0.1.0</span>
    </div>

    <div class="center" data-tauri-drag-region>
      <div @mousedown.stop>
        <ProbePill @activate="$emit('activate-pill')" />
      </div>
    </div>

    <div class="right" @mousedown.stop>
      <button class="wbtn" title="最小化" @click="windowControl('minimize')">
        <svg width="10" height="10" viewBox="0 0 10 10"><path d="M2 5h6" stroke="currentColor" stroke-width="1.2" /></svg>
      </button>
      <button class="wbtn" title="最大化 / 还原" @click="windowControl('maximize')">
        <svg width="10" height="10" viewBox="0 0 10 10">
          <rect x="2.2" y="2.2" width="5.6" height="5.6" rx="1" stroke="currentColor" stroke-width="1.2" fill="none" />
        </svg>
      </button>
      <button class="wbtn wbtn--close" title="关闭" @click="windowControl('close')">
        <svg width="10" height="10" viewBox="0 0 10 10">
          <path d="M2.4 2.4l5.2 5.2M7.6 2.4L2.4 7.6" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
        </svg>
      </button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  position: relative;
  z-index: 20;
  height: 48px;
  flex: none;
  display: flex;
  align-items: center;
  padding: 0 6px 0 16px;
  background: color-mix(in srgb, var(--md-sys-color-surface) 82%, transparent);
  -webkit-backdrop-filter: blur(20px) saturate(150%);
  backdrop-filter: blur(20px) saturate(150%);
  border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 45%, transparent);
}
.left {
  display: flex;
  align-items: center;
  gap: 9px;
  flex: none;
  min-width: 0;
}
.logo {
  width: 26px;
  height: 26px;
  border-radius: 9px;
  display: grid;
  place-items: center;
  color: var(--md-sys-color-on-primary-container);
  background: var(--md-sys-color-primary-container);
  flex: none;
}
.brand {
  font-size: 13px;
  font-weight: 650;
  letter-spacing: 0.2px;
  white-space: nowrap;
}
.ver {
  font-size: 10px;
  color: var(--md-sys-color-on-surface-variant);
  padding: 1px 6px;
  border-radius: 9999px;
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 6%, transparent);
}
.center {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  display: flex;
  justify-content: center;
  pointer-events: none;
}
.center > * {
  pointer-events: auto;
}
.right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 2px;
}
.wbtn {
  width: 40px;
  height: 32px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  color: var(--md-sys-color-on-surface-variant);
  transition: background-color 120ms, color 120ms;
}
.wbtn:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 9%, transparent);
  color: var(--md-sys-color-on-surface);
}
.wbtn--close:hover {
  background: #c42b1c;
  color: #fff;
}
@media (max-width: 599px) {
  .brand,
  .ver {
    display: none;
  }
  .center {
    position: static;
    transform: none;
    margin-left: 10px;
    pointer-events: auto;
  }
  .probe-pill {
    max-width: 200px;
  }
}
</style>
