<script setup lang="ts">
import { ref } from 'vue'

const props = withDefaults(
  defineProps<{
    width: number
    min?: number
    max?: number
    snap?: number[]
    collapsed?: boolean
  }>(),
  { min: 300, max: 520, snap: () => [360, 412], collapsed: false },
)

const emit = defineEmits<{
  (e: 'update:width', v: number): void
  (e: 'collapse', v: boolean): void
}>()

const dragging = ref(false)
let startX = 0
let startW = 0

function onPointerDown(e: PointerEvent) {
  if (props.collapsed) {
    emit('collapse', false)
    return
  }
  dragging.value = true
  startX = e.clientX
  startW = props.width
  ;(e.target as HTMLElement).setPointerCapture(e.pointerId)
  document.body.style.cursor = 'col-resize'
}

function onPointerMove(e: PointerEvent) {
  if (!dragging.value) return
  const next = Math.min(props.max, Math.max(props.min, startW + (startX - e.clientX)))
  emit('update:width', next)
}

function onPointerUp(e: PointerEvent) {
  if (!dragging.value) return
  dragging.value = false
  document.body.style.cursor = ''
  try {
    ;(e.target as HTMLElement).releasePointerCapture(e.pointerId)
  } catch {
    /* ignore */
  }
  // 吸附到推荐宽度
  const nearest = props.snap.reduce(
    (best, s) => (Math.abs(s - props.width) < Math.abs(best - props.width) ? s : best),
    props.snap[0],
  )
  if (Math.abs(nearest - props.width) <= 26) emit('update:width', nearest)
}

function onKey(e: KeyboardEvent) {
  if (e.key === 'ArrowLeft') emit('update:width', Math.min(props.max, props.width + 16))
  else if (e.key === 'ArrowRight') emit('update:width', Math.max(props.min, props.width - 16))
  else if (e.key === 'Enter' || e.key === ' ') emit('collapse', !props.collapsed)
}
</script>

<template>
  <div
    class="splitter"
    :class="{ dragging }"
    role="separator"
    aria-orientation="vertical"
    :aria-valuenow="width"
    :aria-valuemin="min"
    :aria-valuemax="max"
    tabindex="0"
    title="拖拽调整宽度 · 双击折叠"
    @pointerdown.prevent="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
    @dblclick="emit('collapse', !collapsed)"
    @keydown="onKey"
  >
    <span class="grip" />
  </div>
</template>

<style scoped>
.splitter {
  flex: none;
  width: 12px;
  margin: 0 -6px;
  position: relative;
  z-index: 15;
  cursor: col-resize;
  display: grid;
  place-items: center;
  touch-action: none;
}
.grip {
  width: 4px;
  height: 40px;
  border-radius: 9999px;
  background: color-mix(in srgb, var(--md-sys-color-outline) 45%, transparent);
  transition: height 200ms var(--md-sys-motion-spring), background-color 200ms;
}
.splitter:hover .grip,
.splitter.dragging .grip {
  height: 68px;
  background: var(--md-sys-color-primary);
}
.splitter:focus-visible {
  outline: none;
}
.splitter:focus-visible .grip {
  background: var(--md-sys-color-primary);
  height: 68px;
}
</style>
