<script setup lang="ts">
import { computed, ref } from 'vue'
import type { FlashBank } from '@/api/types'
import type { MapSegment } from '@/stores/flash'

const props = withDefaults(
  defineProps<{
    base: number
    size: number
    banks: FlashBank[]
    segments: MapSegment[]
    selected?: number[]
    selectable?: boolean
    progress?: number | null
  }>(),
  { selected: () => [], selectable: false, progress: null },
)
const emit = defineEmits<{ (e: 'toggle-sector', index: number): void }>()

const hover = ref<{ x: number; label: string; sub: string } | null>(null)

const sectors = computed(() =>
  props.banks.flatMap((b) =>
    b.sectors.map((s) => ({
      ...s,
      bank: b.index,
      left: ((s.start - props.base) / props.size) * 100,
      width: ((s.end - s.start + 1) / props.size) * 100,
    })),
  ),
)

const images = computed(() =>
  props.segments.map((s) => ({
    ...s,
    left: Math.max(0, ((s.start - props.base) / props.size) * 100),
    width: Math.min(100, ((Math.min(s.end, props.base + props.size) - Math.max(s.start, props.base)) / props.size) * 100),
  })),
)

const fmt = (n: number) => '0x' + n.toString(16).toUpperCase().padStart(8, '0')
const fmtSize = (n: number) => (n >= 1024 ? `${(n / 1024).toFixed(n % 1024 ? 1 : 0)} KB` : `${n} B`)

function enter(e: MouseEvent, label: string, sub: string) {
  const host = (e.currentTarget as HTMLElement).closest('.map') as HTMLElement
  const r = host.getBoundingClientRect()
  hover.value = { x: e.clientX - r.left, label, sub }
}

const endAddr = computed(() => props.base + props.size)
</script>

<template>
  <div class="map-wrap">
    <div class="map" @mouseleave="hover = null">
      <div class="band">
        <button
          v-for="s in sectors"
          :key="s.index"
          class="sector"
          :class="{ sel: selected.includes(s.index), prot: s.protected }"
          :style="{ left: s.left + '%', width: s.width + '%' }"
          :disabled="!selectable"
          :title="`Sector ${s.index} · ${fmt(s.start)} – ${fmt(s.end)} · ${fmtSize(s.size)}`"
          @click="emit('toggle-sector', s.index)"
          @mouseenter="enter($event, `Sector ${s.index}`, `${fmt(s.start)} – ${fmt(s.end)} · ${fmtSize(s.size)}${s.protected ? ' · 受保护' : ''}`)"
        />
        <div
          v-for="img in images"
          :key="img.id"
          class="image"
          :class="{ off: !img.enabled }"
          :style="{ left: img.left + '%', width: img.width + '%', '--seg-color': img.color }"
          @mouseenter="enter($event, img.name, `${fmt(img.start)} – ${fmt(img.end - 1)}`)"
        >
          <span class="img-label">{{ img.name }}</span>
        </div>
        <div v-if="progress != null" class="progress" :style="{ width: progress + '%' }" />
      </div>

      <div class="axis">
        <span class="mono">{{ fmt(base) }}</span>
        <span class="mono">{{ fmt(base + size / 2) }}</span>
        <span class="mono">{{ fmt(endAddr) }}</span>
      </div>

      <div v-if="hover" class="tooltip" :style="{ left: Math.min(hover.x, 300) + 'px' }">
        <div class="tt-label">{{ hover.label }}</div>
        <div class="tt-sub mono">{{ hover.sub }}</div>
      </div>
    </div>

    <div class="legend">
      <span class="lg"><i class="sw sw-idle" />空闲扇区</span>
      <span v-for="s in segments" :key="s.id" class="lg">
        <i class="sw" :style="{ background: s.color, opacity: s.enabled ? 1 : 0.35 }" />
        {{ s.name }}
      </span>
      <span class="lg"><i class="sw sw-prot" />写保护</span>
    </div>
  </div>
</template>

<style scoped>
.map-wrap {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.map {
  position: relative;
}
.band {
  position: relative;
  height: 54px;
  border-radius: 12px;
  overflow: hidden;
  background: var(--md-sys-color-surface-container-high);
  display: flex;
}
.sector {
  position: absolute;
  top: 0;
  bottom: 0;
  border-right: 1px solid var(--md-sys-color-surface);
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 7%, transparent);
  transition: background-color 140ms;
  padding: 0;
  cursor: default;
}
.sector:last-of-type {
  border-right: 0;
}
.sector:not(:disabled) {
  cursor: pointer;
}
.sector:not(:disabled):hover {
  background: color-mix(in srgb, var(--md-sys-color-primary) 22%, transparent);
}
.sector.sel {
  background: color-mix(in srgb, var(--md-sys-color-primary) 34%, transparent);
}
.sector.prot {
  background-image: repeating-linear-gradient(
    45deg,
    color-mix(in srgb, var(--md-sys-color-error) 26%, transparent) 0 3px,
    transparent 3px 8px
  );
}
.image {
  position: absolute;
  top: 10px;
  height: 34px;
  border-radius: 7px;
  background: color-mix(in srgb, var(--seg-color) 76%, transparent);
  box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.28), 0 3px 10px -4px var(--seg-color);
  overflow: hidden;
  display: flex;
  align-items: center;
  pointer-events: auto;
  transition: opacity 160ms;
  min-width: 3px;
}
.image.off {
  opacity: 0.35;
}
.img-label {
  font-size: 10px;
  font-weight: 700;
  color: #fff;
  padding: 0 7px;
  white-space: nowrap;
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.35);
  overflow: hidden;
  text-overflow: ellipsis;
}
.progress {
  position: absolute;
  left: 0;
  bottom: 0;
  height: 3px;
  background: var(--md-sys-color-primary);
  box-shadow: 0 0 10px var(--md-sys-color-primary);
  transition: width 240ms linear;
}
.axis {
  display: flex;
  justify-content: space-between;
  margin-top: 6px;
  font-size: 10px;
  color: var(--md-sys-color-on-surface-variant);
}
.tooltip {
  position: absolute;
  bottom: calc(100% + 8px);
  transform: translateX(-50%);
  background: var(--md-sys-color-inverse-surface);
  color: var(--md-sys-color-inverse-on-surface);
  padding: 7px 10px;
  border-radius: 10px;
  pointer-events: none;
  z-index: 5;
  white-space: nowrap;
  box-shadow: var(--md-sys-elevation-2);
}
.tt-label {
  font-size: 12px;
  font-weight: 600;
}
.tt-sub {
  font-size: 11px;
  opacity: 0.8;
}
.legend {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  font-size: 11px;
  color: var(--md-sys-color-on-surface-variant);
}
.lg {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.sw {
  width: 12px;
  height: 12px;
  border-radius: 3px;
  display: inline-block;
}
.sw-idle {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 14%, transparent);
}
.sw-prot {
  background: repeating-linear-gradient(
    45deg,
    color-mix(in srgb, var(--md-sys-color-error) 55%, transparent) 0 2px,
    transparent 2px 5px
  );
}
</style>
