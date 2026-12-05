<script setup lang="ts">
import { ref, watch, nextTick } from 'vue'
import Icon from './Icon.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    title: string
    message?: string
    risk?: string
    confirmLabel?: string
    /** 要求输入这段文字才能确认，给最危险的操作 */
    requireText?: string
  }>(),
  { confirmLabel: '确认执行', message: '', risk: '', requireText: '' },
)
const emit = defineEmits<{ (e: 'confirm'): void; (e: 'cancel'): void }>()

const typed = ref('')
const inputEl = ref<HTMLInputElement | null>(null)

watch(
  () => props.open,
  async (v) => {
    typed.value = ''
    if (v) {
      await nextTick()
      inputEl.value?.focus()
    }
  },
)

const canConfirm = () => !props.requireText || typed.value.trim() === props.requireText
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div v-if="open" class="scrim" @click.self="emit('cancel')">
        <Transition name="pop" appear>
          <div class="glass glass-pop" role="alertdialog" aria-modal="true" :aria-label="title">
            <div class="head">
              <span class="warn-ico"><Icon name="warn" :size="22" /></span>
              <div>
                <h3 class="ts-title-large">{{ title }}</h3>
                <p v-if="message" class="ts-body-medium muted msg">{{ message }}</p>
              </div>
            </div>
            <p v-if="risk" class="risk ts-body-small">{{ risk }}</p>
            <div v-if="requireText" class="field" style="margin-top: 14px">
              <label class="field-label">输入 <span class="mono">{{ requireText }}</span> 以继续</label>
              <input ref="inputEl" v-model="typed" class="input mono" autocomplete="off" spellcheck="false" />
            </div>
            <div class="actions">
              <button class="btn btn-text" @click="emit('cancel')">取消</button>
              <button class="btn btn-danger" :disabled="!canConfirm()" @click="emit('confirm')">
                {{ confirmLabel }}
              </button>
            </div>
          </div>
        </Transition>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.scrim {
  position: fixed;
  inset: 0;
  z-index: 200;
  display: grid;
  place-items: center;
  padding: 24px;
  background: var(--scrim);
  -webkit-backdrop-filter: blur(3px);
  backdrop-filter: blur(3px);
}
.glass-pop {
  width: min(440px, 100%);
}
.head {
  display: flex;
  gap: 14px;
  align-items: flex-start;
}
.warn-ico {
  width: 44px;
  height: 44px;
  border-radius: 14px;
  flex: none;
  display: grid;
  place-items: center;
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
}
.msg {
  margin-top: 4px;
}
.risk {
  margin-top: 16px;
  padding: 12px 14px;
  border-radius: 14px;
  background: color-mix(in srgb, var(--md-sys-color-error) 12%, transparent);
  color: var(--md-sys-color-error);
  line-height: 1.55;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 20px;
}
</style>
