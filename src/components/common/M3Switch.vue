<script setup lang="ts">
import Icon from './Icon.vue'

defineProps<{ modelValue: boolean; disabled?: boolean }>()
const emit = defineEmits<{ (e: 'update:modelValue', v: boolean): void }>()
</script>

<template>
  <button
    class="sw"
    :class="{ on: modelValue }"
    role="switch"
    :aria-checked="modelValue"
    :disabled="disabled"
    @click="emit('update:modelValue', !modelValue)"
  >
    <span class="thumb">
      <Icon v-if="modelValue" name="check" :size="12" :stroke="2.4" />
    </span>
  </button>
</template>

<style scoped>
.sw {
  width: 52px;
  height: 32px;
  flex: none;
  border-radius: 9999px;
  border: 2px solid var(--md-sys-color-outline);
  background: var(--md-sys-color-surface-container-highest);
  position: relative;
  transition: background-color 220ms var(--md-sys-motion-spring), border-color 220ms var(--md-sys-motion-spring);
  padding: 0;
}
.sw.on {
  background: var(--md-sys-color-primary);
  border-color: var(--md-sys-color-primary);
}
.sw:disabled {
  opacity: 0.38;
}
.thumb {
  position: absolute;
  top: 50%;
  left: 6px;
  width: 16px;
  height: 16px;
  border-radius: 9999px;
  background: var(--md-sys-color-outline);
  transform: translateY(-50%);
  display: grid;
  place-items: center;
  color: var(--md-sys-color-on-primary);
  transition: left 260ms var(--md-sys-motion-spring), width 260ms var(--md-sys-motion-spring),
    height 260ms var(--md-sys-motion-spring), background-color 200ms;
}
.sw.on .thumb {
  left: 22px;
  width: 24px;
  height: 24px;
  background: var(--md-sys-color-on-primary);
  color: var(--md-sys-color-primary);
}
</style>
