<script setup lang="ts">
import { computed } from 'vue'

export interface SegOption {
  value: string | number
  label: string
}

const props = withDefaults(
  defineProps<{ modelValue: string | number; options: SegOption[]; glass?: boolean; dense?: boolean }>(),
  { glass: true, dense: false },
)
const emit = defineEmits<{ (e: 'update:modelValue', v: string | number): void }>()

const index = computed(() => Math.max(0, props.options.findIndex((o) => o.value === props.modelValue)))
</script>

<template>
  <div
    class="seg"
    :class="{ 'seg--glass': glass, 'seg--dense': dense }"
    :style="{ '--n': options.length, '--i': index }"
    role="radiogroup"
  >
    <span class="thumb" aria-hidden="true" />
    <button
      v-for="o in options"
      :key="o.value"
      class="seg-item"
      role="radio"
      :aria-checked="o.value === modelValue"
      :class="{ active: o.value === modelValue }"
      @click="emit('update:modelValue', o.value)"
    >
      {{ o.label }}
    </button>
  </div>
</template>

<style scoped>
.seg {
  position: relative;
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: 1fr;
  align-items: stretch;
  height: 44px;
  padding: 4px;
  border-radius: 9999px;
  background: var(--md-sys-color-surface-container-high);
  isolation: isolate;
}
.seg--glass {
  background: color-mix(in srgb, var(--md-sys-color-surface-container-highest) 55%, transparent);
  -webkit-backdrop-filter: blur(18px) saturate(170%);
  backdrop-filter: blur(18px) saturate(170%);
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14), 0 4px 14px -8px rgba(0, 0, 0, 0.4);
}
.seg--dense {
  height: 36px;
  padding: 3px;
}
.thumb {
  position: absolute;
  top: 4px;
  bottom: 4px;
  left: 4px;
  width: calc((100% - 8px) / var(--n));
  transform: translateX(calc(var(--i) * 100%));
  border-radius: 9999px;
  background: var(--md-sys-color-primary);
  box-shadow: 0 2px 8px -2px color-mix(in srgb, var(--md-sys-color-primary) 60%, transparent),
    inset 0 1px 1px rgba(255, 255, 255, 0.3);
  transition: transform 320ms var(--md-sys-motion-spring), background-color 200ms;
  z-index: 0;
}
.seg--dense .thumb {
  top: 3px;
  bottom: 3px;
  left: 3px;
  width: calc((100% - 6px) / var(--n));
}
.seg-item {
  position: relative;
  z-index: 1;
  border-radius: 9999px;
  font-size: 13px;
  font-weight: 500;
  color: var(--md-sys-color-on-surface-variant);
  transition: color 200ms;
  white-space: nowrap;
  padding: 0 8px;
}
.seg-item.active {
  color: var(--md-sys-color-on-primary);
  font-weight: 600;
}
.seg--dense .seg-item {
  font-size: 12px;
}
</style>
