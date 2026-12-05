<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import Icon from '@/components/common/Icon.vue'
import { useConsoleStore } from '@/stores/console'
import { useUiStore } from '@/stores/ui'
import { tcl } from '@/api/tauri'

const props = withDefaults(defineProps<{ mode?: 'drawer' | 'sheet' }>(), { mode: 'drawer' })

const cs = useConsoleStore()
const ui = useUiStore()

const listEl = ref<HTMLElement | null>(null)
const inputEl = ref<HTMLInputElement | null>(null)
const command = ref('')
const autoScroll = ref(true)

const shown = computed(() => cs.visible.slice(-1200))

function time(ts: number): string {
  const d = new Date(ts)
  return d.toLocaleTimeString('zh-CN', { hour12: false }) + '.' + String(d.getMilliseconds()).padStart(3, '0')
}

function scrollToBottom() {
  const el = listEl.value
  if (!el) return
  el.scrollTop = el.scrollHeight
}

watch(
  () => cs.lines.length,
  async () => {
    if (!autoScroll.value) return
    await nextTick()
    scrollToBottom()
  },
)

onMounted(() => {
  setTimeout(scrollToBottom, 40)
})

function onScroll() {
  const el = listEl.value
  if (!el) return
  autoScroll.value = el.scrollHeight - el.scrollTop - el.clientHeight < 48
}

async function send() {
  const cmd = command.value.trim()
  if (!cmd) return
  cs.remember(cmd)
  command.value = ''
  try {
    await tcl(cmd)
  } catch (e) {
    cs.push('error', String(e))
  }
}

function onKey(e: KeyboardEvent) {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault()
    void send()
  } else if (e.key === 'ArrowUp') {
    e.preventDefault()
    const v = cs.historyPrev()
    if (v != null) command.value = v
  } else if (e.key === 'ArrowDown') {
    e.preventDefault()
    const v = cs.historyNext()
    if (v != null) command.value = v
  }
}

async function copyAll() {
  const text = cs.exportText()
  try {
    await navigator.clipboard.writeText(text)
    ui.toast('日志已复制', 'success', `${cs.visible.length} 行`)
  } catch {
    ui.toast('复制失败', 'error')
  }
}

function exportLog() {
  const text = cs.exportText()
  const blob = new Blob([text], { type: 'text/plain;charset=utf-8' })
  const a = document.createElement('a')
  a.href = URL.createObjectURL(blob)
  a.download = `openocd-${new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19)}.log`
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 2000)
}
</script>

<template>
  <section class="console" :class="`console--${props.mode}`">
    <header class="c-head">
      <div class="row" style="gap: 8px">
        <Icon name="terminal" :size="17" />
        <span class="ts-title-small">Tcl 控制台</span>
        <span class="chip mono" style="height: 22px; font-size: 10px">{{ cs.lines.length }}</span>
        <span v-if="cs.errorCount" class="chip chip--error mono" style="height: 22px; font-size: 10px">
          {{ cs.errorCount }} ERR
        </span>
      </div>

      <div class="tools">
        <div class="filters">
          <button
            v-for="f in (['all', 'cmd', 'err'] as const)"
            :key="f"
            class="fbtn"
            :class="{ on: cs.filter === f }"
            @click="cs.filter = f"
          >
            {{ f === 'all' ? 'ALL' : f === 'cmd' ? 'CMD' : 'ERR' }}
          </button>
        </div>
        <div class="searchbox">
          <Icon name="search" :size="14" />
          <input v-model="cs.search" placeholder="搜索…" spellcheck="false" />
        </div>
        <button class="icon-btn sm" title="复制全部" @click="copyAll"><Icon name="copy" :size="16" /></button>
        <button class="icon-btn sm" title="导出日志" @click="exportLog"><Icon name="save" :size="16" /></button>
        <button class="icon-btn sm" title="清空" @click="cs.clear()"><Icon name="trash" :size="16" /></button>
        <button v-if="props.mode === 'drawer'" class="icon-btn sm" title="收起" @click="ui.consoleOpen = false">
          <Icon name="down" :size="16" />
        </button>
      </div>
    </header>

    <div ref="listEl" class="c-list selectable" @scroll="onScroll">
      <div v-for="l in shown" :key="l.id" class="line" :class="`line--${l.kind}`">
        <span class="ts mono">{{ time(l.ts) }}</span>
        <span class="tx mono">{{ l.text }}</span>
      </div>
      <div v-if="!shown.length" class="empty tiny">还没有输出。连接目标或敲一条 Tcl 命令。</div>
    </div>

    <footer class="c-input">
      <span class="prompt mono">›</span>
      <input
        ref="inputEl"
        v-model="command"
        class="input mono"
        placeholder="直接输入 Tcl，例如 flash banks / mdw 0x20000000 4"
        spellcheck="false"
        @keydown="onKey"
      />
      <button class="btn btn-filled btn-sm" @click="send">发送</button>
    </footer>
  </section>
</template>

<style scoped>
.console {
  display: flex;
  flex-direction: column;
  min-height: 0;
  background: var(--md-sys-color-surface-container-lowest);
  overflow: hidden;
}
.console--drawer {
  border-top: 1px solid var(--md-sys-color-outline-variant);
  height: 300px;
  flex: none;
}
.console--sheet {
  height: 100%;
  border-left: 1px solid var(--md-sys-color-outline-variant);
}
.c-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 12px;
  border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 55%, transparent);
  flex: none;
  flex-wrap: wrap;
}
.tools {
  display: flex;
  align-items: center;
  gap: 4px;
}
.filters {
  display: flex;
  padding: 2px;
  border-radius: 9999px;
  background: var(--md-sys-color-surface-container-high);
}
.fbtn {
  height: 24px;
  padding: 0 9px;
  border-radius: 9999px;
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.6px;
  color: var(--md-sys-color-on-surface-variant);
}
.fbtn.on {
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
}
.searchbox {
  display: flex;
  align-items: center;
  gap: 5px;
  height: 30px;
  padding: 0 9px;
  border-radius: 9999px;
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface-variant);
}
.searchbox input {
  width: 100px;
  border: 0;
  outline: none;
  background: transparent;
  font-size: 12px;
}
.c-list {
  flex: 1;
  overflow-y: auto;
  padding: 6px 0;
  font-size: 11.5px;
  line-height: 1.55;
  min-height: 0;
}
.line {
  display: flex;
  gap: 10px;
  padding: 1px 12px;
  white-space: pre-wrap;
  word-break: break-word;
  content-visibility: auto;
  contain-intrinsic-size: auto 18px;
}
.line:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 4%, transparent);
}
.ts {
  flex: none;
  width: 84px;
  color: var(--md-sys-color-on-surface-variant);
  opacity: 0.55;
  font-size: 10px;
  padding-top: 1px;
}
.tx {
  flex: 1;
  min-width: 0;
}
.line--cmd .tx {
  color: var(--md-sys-color-primary);
  font-weight: 600;
}
.line--stderr .tx {
  color: #e8a33d;
}
.line--error .tx {
  color: var(--md-sys-color-error);
}
.line--info .tx {
  color: var(--md-sys-color-on-surface-variant);
  font-style: italic;
}
.empty {
  padding: 24px;
  text-align: center;
  color: var(--md-sys-color-on-surface-variant);
}
.c-input {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 55%, transparent);
  background: var(--md-sys-color-surface-container-low);
}
.prompt {
  color: var(--md-sys-color-primary);
  font-weight: 700;
  font-size: 15px;
  padding-left: 4px;
}
.c-input .input {
  height: 36px;
  border-radius: 10px;
  font-size: 12px;
  background: var(--md-sys-color-surface-container);
}
.console--sheet .c-head {
  padding: 10px 10px;
}
.console--sheet .searchbox input {
  width: 64px;
}
@media (max-width: 720px) {
  .searchbox {
    display: none;
  }
}
</style>
