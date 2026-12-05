<script setup lang="ts">
import { computed } from 'vue'
import Icon from '@/components/common/Icon.vue'
import { useConnectionStore } from '@/stores/connection'

const conn = useConnectionStore()

const tone = computed(() => {
  if (conn.linkState === 'error') return 'hero--error'
  if (conn.connected) return 'hero--ok'
  if (conn.linkState === 'connecting') return 'hero--busy'
  return 'hero--idle'
})

const title = computed(() => {
  if (conn.connecting) return '正在建立连接…'
  if (conn.linkState === 'error') return '连接失败'
  if (!conn.connected) return '未连接目标'
  const s = conn.summary
  return s?.family ?? s?.core ?? '目标已连接'
})

const subtitle = computed(() => {
  if (conn.linkState === 'error') return conn.error?.slice(0, 120) ?? '看看右侧的 Tcl 控制台'
  if (!conn.connected) return '选好探针和目标，或者留空 target 直接盲测'
  const s = conn.summary
  const parts = [s?.core, conn.chip?.rdp].filter(Boolean)
  return parts.join(' · ') || '已 halt，等待操作'
})

const flashText = computed(() => {
  const n = conn.flashSize
  if (!n) return null
  return n >= 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(n % (1024 * 1024) ? 2 : 0)} MB Flash` : `${(n / 1024).toFixed(0)} KB Flash`
})

const speedText = computed(() => {
  const k = conn.cfg.speedKhz
  return k >= 1000 ? `${k / 1000} MHz` : `${k} kHz`
})

const transportText = computed(() => conn.cfg.transport.toUpperCase())
</script>

<template>
  <section class="hero card-hero" :class="tone">
    <div class="watermark" aria-hidden="true">
      <Icon :name="conn.connected ? 'chip' : conn.linkState === 'error' ? 'warn' : 'target'" :size="180" :stroke="0.8" />
    </div>

    <div class="hero-inner">
      <div class="hero-top">
        <div class="hero-icon">
          <Icon :name="conn.connected ? 'bolt' : conn.linkState === 'error' ? 'warn' : 'usb'" :size="26" :stroke="1.9" />
        </div>
        <div class="hero-text">
          <div class="eyebrow">
            <span class="dot" :class="{ live: conn.connected, err: conn.linkState === 'error' }" />
            {{ conn.connected ? 'LINK ACTIVE' : conn.connecting ? 'CONNECTING' : conn.linkState === 'error' ? 'LINK ERROR' : 'NO TARGET' }}
          </div>
          <h1 class="ts-headline-medium-emph title">{{ title }}</h1>
          <p class="ts-body-small sub">{{ subtitle }}</p>
        </div>
        <div class="hero-actions">
          <button v-if="conn.connected" class="btn btn-sm btn-tonal" @click="conn.refresh()" title="重新读取 flash probe / flash info">
            <Icon name="refresh" :size="15" /> 刷新
          </button>
          <button v-else class="btn btn-sm btn-filled" @click="conn.connect()" :disabled="conn.connecting">
            连接
          </button>
        </div>
      </div>

      <div class="chips">
        <span v-if="conn.summary?.core" class="chip"><Icon name="chip" :size="13" /> {{ conn.summary.core }}</span>
        <span v-if="flashText" class="chip mono">{{ flashText }}</span>
        <span v-if="conn.chip?.rdp" class="chip" :class="conn.chip.rdp.toLowerCase().includes('0') ? 'chip--primary' : 'chip--error'">
          <Icon name="shield" :size="13" /> {{ conn.chip.rdp }}
        </span>
        <span class="chip mono">{{ speedText }} · {{ transportText }}</span>
        <span v-if="conn.summary?.idcode" class="chip mono">ID {{ conn.summary.idcode }}</span>
        <span v-if="conn.cfg.serial" class="chip mono truncate" style="max-width: 220px">{{ conn.cfg.serial }}</span>
      </div>
    </div>
  </section>
</template>

<style scoped>
.hero {
  position: relative;
  isolation: isolate;
  min-height: 150px;
  display: flex;
  align-items: center;
  transition: background-color 300ms var(--md-sys-motion-spring), color 300ms;
}
.hero--ok {
  background:
    radial-gradient(120% 160% at 0% 0%, color-mix(in srgb, var(--md-sys-color-primary) 26%, transparent), transparent 58%),
    linear-gradient(135deg, var(--md-sys-color-primary-container), color-mix(in srgb, var(--md-sys-color-tertiary-container) 40%, var(--md-sys-color-primary-container)));
  color: var(--md-sys-color-on-primary-container);
}
.hero--idle {
  background: var(--md-sys-color-surface-container);
  color: var(--md-sys-color-on-surface);
}
.hero--busy {
  background:
    radial-gradient(120% 160% at 0% 0%, color-mix(in srgb, var(--md-sys-color-tertiary) 20%, transparent), transparent 60%),
    var(--md-sys-color-surface-container-high);
}
.hero--error {
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
}
.watermark {
  position: absolute;
  right: 26px;
  top: 50%;
  transform: translateY(-50%);
  opacity: 0.07;
  z-index: -1;
  pointer-events: none;
}
.hero--ok .watermark {
  opacity: 0.12;
}
.hero-inner {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.hero-top {
  display: flex;
  align-items: flex-start;
  gap: 16px;
}
.hero-icon {
  width: 56px;
  height: 56px;
  flex: none;
  border-radius: 18px;
  display: grid;
  place-items: center;
  background: color-mix(in srgb, currentColor 12%, transparent);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, currentColor 14%, transparent);
}
.hero-text {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.eyebrow {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 1.4px;
  opacity: 0.7;
}
.dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: currentColor;
  opacity: 0.5;
}
.dot.live {
  background: #38d66b;
  opacity: 1;
  box-shadow: 0 0 8px #38d66b;
}
.dot.err {
  background: var(--md-sys-color-error);
  opacity: 1;
}
.title {
  margin-top: 2px;
}
.sub {
  opacity: 0.78;
  margin-top: 2px;
}
.hero-actions {
  flex: none;
  display: flex;
  gap: 8px;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.chips .chip {
  background: color-mix(in srgb, currentColor 10%, transparent);
  color: inherit;
  height: 26px;
  font-size: 11px;
  box-shadow: inset 0 0 0 1px color-mix(in srgb, currentColor 10%, transparent);
}
.hero--ok .chips .chip--primary {
  background: color-mix(in srgb, var(--md-sys-color-primary) 22%, transparent);
  color: inherit;
}
.hero--ok .chips .chip--error {
  background: #ba1a1a;
  color: #fff;
}
</style>
