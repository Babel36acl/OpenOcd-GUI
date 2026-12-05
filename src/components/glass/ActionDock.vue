<script setup lang="ts">
import { computed } from 'vue'
import Icon from '@/components/common/Icon.vue'
import { useFlashStore } from '@/stores/flash'
import { useConnectionStore } from '@/stores/connection'

const flash = useFlashStore()
const conn = useConnectionStore()

defineEmits<{ (e: 'dump'): void; (e: 'danger'): void; (e: 'reset'): void }>()

const pct = computed(() => flash.progress?.percent ?? 0)
const stageLabel = computed(() => {
  const p = flash.progress
  if (!p) return ''
  if (p.stage === 'erase') return '擦除'
  if (p.stage === 'program') return '写入'
  if (p.stage === 'verify') return '校验'
  if (p.stage === 'dump') return '回读'
  return '执行'
})
</script>

<template>
  <div class="dock-holder">
    <div class="action-dock glass glass--pill">
      <button
        class="gbtn gbtn--accent main"
        :disabled="!conn.connected || flash.running || !flash.enabledImages.length"
        @click="flash.run()"
      >
        <template v-if="flash.running">
          <span class="mini-progress"><span :style="{ width: pct + '%' }" /></span>
          <span class="mono">{{ stageLabel }} {{ pct }}%</span>
        </template>
        <template v-else>
          <Icon name="download" :size="18" :stroke="2" />
          烧录<span v-if="flash.options.verify">并校验</span>
        </template>
      </button>

      <div class="glass-divider" />

      <button class="gbtn" :disabled="!conn.connected || flash.running" @click="$emit('dump')">
        <Icon name="upload" :size="17" />
        回读
      </button>
      <button class="gbtn" :disabled="!conn.connected" @click="$emit('reset')">
        <Icon name="power" :size="17" />
        复位
      </button>

      <div class="glass-divider" />

      <button class="gbtn gbtn--danger danger" :disabled="!conn.connected || flash.running" @click="$emit('danger')">
        <Icon name="erase" :size="17" />
        擦除 / 解锁
      </button>
    </div>
    <div v-if="flash.progress && flash.running" class="progress-meta mono">
      {{ flash.progress.label }} · {{ (flash.progress.bytesDone / 1024).toFixed(0) }} /
      {{ (flash.progress.bytesTotal / 1024).toFixed(0) }} KB
      <span v-if="flash.progress.kbps"> · {{ flash.progress.kbps }} KB/s</span>
    </div>
  </div>
</template>

<style scoped>
.dock-holder {
  position: absolute;
  left: 50%;
  bottom: 18px;
  transform: translateX(-50%);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  z-index: 40;
  pointer-events: none;
}
.action-dock {
  pointer-events: auto;
  max-width: calc(100vw - 48px);
  flex-wrap: wrap;
  justify-content: center;
}
.gbtn {
  height: 42px;
  padding: 0 16px;
}
.main {
  min-width: 150px;
}
.danger {
  color: var(--md-sys-color-on-error);
}
.mini-progress {
  width: 56px;
  height: 4px;
  border-radius: 9999px;
  background: color-mix(in srgb, var(--md-sys-color-on-primary) 26%, transparent);
  overflow: hidden;
}
.mini-progress span {
  display: block;
  height: 100%;
  background: var(--md-sys-color-on-primary);
  transition: width 200ms linear;
}
.progress-meta {
  font-size: 10.5px;
  color: var(--md-sys-color-on-surface-variant);
  background: color-mix(in srgb, var(--md-sys-color-surface) 78%, transparent);
  padding: 3px 10px;
  border-radius: 9999px;
  -webkit-backdrop-filter: blur(10px);
  backdrop-filter: blur(10px);
}
@media (max-width: 720px) {
  .action-dock {
    gap: 2px;
    padding: 5px;
  }
  .gbtn {
    padding: 0 11px;
    font-size: 12.5px;
    height: 40px;
  }
  .glass-divider {
    display: none;
  }
}
</style>
