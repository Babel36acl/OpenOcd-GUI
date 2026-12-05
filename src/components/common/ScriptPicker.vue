<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import Icon from './Icon.vue'
import type { ScriptEntry } from '@/api/types'

const props = withDefaults(
  defineProps<{
    modelValue: string | null
    options: ScriptEntry[]
    placeholder?: string
    allowEmpty?: boolean
    emptyLabel?: string
  }>(),
  { placeholder: '选择脚本…', allowEmpty: false, emptyLabel: '不使用' },
)
const emit = defineEmits<{ (e: 'update:modelValue', v: string | null): void }>()

const open = ref(false)
const query = ref('')
const root = ref<HTMLElement | null>(null)

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return props.options
  return props.options.filter((o) => o.rel.toLowerCase().includes(q))
})

const currentLabel = computed(() => {
  if (!props.modelValue) return props.emptyLabel
  return props.options.find((o) => o.rel === props.modelValue)?.name ?? props.modelValue.split('/').pop() ?? props.modelValue
})

function toggle() {
  open.value = !open.value
  if (open.value) query.value = ''
}

function pick(v: string | null) {
  emit('update:modelValue', v)
  open.value = false
}

function onDocDown(e: MouseEvent) {
  if (root.value && !root.value.contains(e.target as Node)) open.value = false
}

watch(open, (v) => {
  if (v) document.addEventListener('mousedown', onDocDown)
  else document.removeEventListener('mousedown', onDocDown)
})
onBeforeUnmount(() => document.removeEventListener('mousedown', onDocDown))
</script>

<template>
  <div ref="root" class="picker">
    <button type="button" class="input picker-btn" :class="{ open }" @click="toggle">
      <span class="truncate" :class="{ placeholder: !modelValue }">{{ currentLabel }}</span>
      <Icon name="down" :size="16" class="chev" />
    </button>
    <Transition name="pop">
      <div v-if="open" class="menu card-outlined">
        <div class="search-row">
          <Icon name="search" :size="16" class="muted" />
          <input v-model="query" class="search" placeholder="搜索脚本…" autofocus spellcheck="false" />
        </div>
        <div class="list">
          <button v-if="allowEmpty" class="opt" :class="{ sel: !modelValue }" @click="pick(null)">
            {{ emptyLabel }}
          </button>
          <button
            v-for="o in filtered"
            :key="o.rel"
            class="opt"
            :class="{ sel: o.rel === modelValue }"
            :title="o.rel"
            @click="pick(o.rel)"
          >
            <span class="truncate">{{ o.name }}</span>
            <span class="path tiny">{{ o.rel.split('/').slice(0, -1).join('/') }}</span>
          </button>
          <div v-if="!filtered.length" class="empty tiny">没有匹配的脚本</div>
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.picker {
  position: relative;
}
.picker-btn {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  text-align: left;
  cursor: pointer;
  padding-right: 12px;
}
.picker-btn.open {
  border-color: var(--md-sys-color-primary);
}
.placeholder {
  color: var(--md-sys-color-on-surface-variant);
}
.chev {
  opacity: 0.6;
  transition: transform 200ms var(--md-sys-motion-spring);
}
.picker-btn.open .chev {
  transform: rotate(180deg);
}
.menu {
  position: absolute;
  z-index: 60;
  top: calc(100% + 6px);
  left: 0;
  right: 0;
  padding: 8px;
  background: var(--md-sys-color-surface-container-high);
  box-shadow: var(--md-sys-elevation-3);
  border-radius: 16px;
  max-height: 320px;
  display: flex;
  flex-direction: column;
}
.search-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 8px;
  height: 36px;
  border-radius: 10px;
  background: var(--md-sys-color-surface-container-highest);
  flex: none;
}
.search {
  flex: 1;
  border: 0;
  background: transparent;
  outline: none;
  font-size: 13px;
  min-width: 0;
}
.list {
  overflow-y: auto;
  margin-top: 6px;
  min-height: 0;
}
.opt {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  width: 100%;
  padding: 7px 10px;
  border-radius: 10px;
  text-align: left;
  font-size: 13px;
  gap: 1px;
}
.opt:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 7%, transparent);
}
.opt.sel {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}
.path {
  color: var(--md-sys-color-on-surface-variant);
  font-family: var(--font-mono);
  font-size: 10px;
}
.empty {
  padding: 12px;
  text-align: center;
  color: var(--md-sys-color-on-surface-variant);
}
</style>
