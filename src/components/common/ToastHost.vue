<script setup lang="ts">
import Icon from './Icon.vue'
import { useUiStore } from '@/stores/ui'

const ui = useUiStore()
const iconFor = (k: string) =>
  k === 'error' ? 'warn' : k === 'success' ? 'check' : k === 'warn' ? 'warn' : 'info'
</script>

<template>
  <Teleport to="body">
    <div class="toast-host">
      <TransitionGroup name="toast">
        <div v-for="t in ui.toasts" :key="t.id" class="toast glass" :class="`toast--${t.kind}`" @click="ui.dismiss(t.id)">
          <span class="ico"><Icon :name="iconFor(t.kind)" :size="18" /></span>
          <div class="body">
            <div class="msg">{{ t.message }}</div>
            <div v-if="t.detail" class="detail">{{ t.detail }}</div>
          </div>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style scoped>
.toast-host {
  position: fixed;
  right: 20px;
  bottom: 20px;
  z-index: 300;
  display: flex;
  flex-direction: column;
  gap: 8px;
  align-items: flex-end;
  pointer-events: none;
}
.toast {
  pointer-events: auto;
  display: flex;
  gap: 10px;
  align-items: flex-start;
  max-width: 380px;
  padding: 12px 16px;
  border-radius: 18px;
  cursor: pointer;
}
.ico {
  width: 22px;
  height: 22px;
  border-radius: 9999px;
  display: grid;
  place-items: center;
  flex: none;
  margin-top: 1px;
  color: var(--md-sys-color-primary);
}
.toast--error .ico { color: var(--md-sys-color-error); }
.toast--success .ico { color: #38d66b; }
.toast--warn .ico { color: #e8a33d; }
.msg {
  font-size: 13px;
  font-weight: 600;
}
.detail {
  font-size: 11.5px;
  color: var(--md-sys-color-on-surface-variant);
  margin-top: 2px;
  line-height: 1.45;
  word-break: break-word;
}
.toast-enter-active { transition: opacity 220ms var(--md-sys-motion-spring), transform 300ms var(--md-sys-motion-spring); }
.toast-leave-active { transition: opacity 150ms ease, transform 150ms ease; position: absolute; }
.toast-enter-from { opacity: 0; transform: translateY(12px) scale(0.96); }
.toast-leave-to { opacity: 0; transform: translateX(20px); }
@media (max-width: 599px) {
  .toast-host { left: 12px; right: 12px; bottom: 88px; align-items: stretch; }
  .toast { max-width: none; }
}
</style>
