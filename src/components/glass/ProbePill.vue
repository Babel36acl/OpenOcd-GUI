<script setup lang="ts">
import { computed } from 'vue'
import { useConnectionStore } from '@/stores/connection'

const conn = useConnectionStore()

const label = computed(() => {
  if (conn.linkState === 'connecting') return '正在连接探针…'
  if (conn.linkState === 'error') return '连接异常 · 点此查看'
  if (conn.connected) {
    const s = conn.summary
    return s?.family ?? s?.core ?? '已连接'
  }
  return '未连接 · 未找到目标'
})

const speed = computed(() => {
  if (!conn.connected) return ''
  const khz = conn.cfg.speedKhz
  return khz >= 1000 ? `${(khz / 1000).toFixed(khz % 1000 ? 1 : 0)} MHz` : `${khz} kHz`
})

const dotClass = computed(() => ({
  'dot--ok': conn.connected,
  'dot--busy': conn.linkState === 'connecting',
  'dot--err': conn.linkState === 'error',
}))

defineEmits<{ (e: 'activate'): void }>()
</script>

<template>
  <button class="probe-pill glass glass--pill" type="button" @click="$emit('activate')">
    <span class="dot" :class="dotClass" />
    <span class="label truncate">{{ label }}</span>
    <span v-if="speed" class="chip speed mono">{{ speed }}</span>
    <svg class="chev" width="14" height="14" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path d="M7 10l5 5 5-5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
  </button>
</template>

<style scoped>
.probe-pill {
  max-width: 380px;
  min-width: 190px;
}
.label {
  font-size: 12px;
  font-weight: 500;
  letter-spacing: 0.2px;
}
.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--md-sys-color-outline);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--md-sys-color-outline) 22%, transparent);
  flex: none;
}
.dot--ok {
  background: #38d66b;
  box-shadow: 0 0 0 3px color-mix(in srgb, #38d66b 24%, transparent), 0 0 10px #38d66b88;
}
.dot--busy {
  background: var(--md-sys-color-tertiary);
  animation: pulse 1.1s ease-in-out infinite;
}
.dot--err {
  background: var(--md-sys-color-error);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--md-sys-color-error) 24%, transparent);
}
.speed {
  height: 24px;
  padding: 0 9px;
  font-size: 11px;
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 9%, transparent);
  color: var(--md-sys-color-on-surface);
}
.chev {
  opacity: 0.55;
  flex: none;
}
@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.35; }
}
</style>
