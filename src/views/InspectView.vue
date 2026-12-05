<script setup lang="ts">
import { computed, ref } from 'vue'
import Icon from '@/components/common/Icon.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import { useConnectionStore } from '@/stores/connection'
import { useFlashStore } from '@/stores/flash'
import { useUiStore } from '@/stores/ui'
import { pickSaveFile } from '@/api/tauri'
import * as api from '@/api/tauri'
import type { CoreRegisters } from '@/api/types'

const conn = useConnectionStore()
const flash = useFlashStore()
const ui = useUiStore()

const coreState = ref<'unknown' | 'halted' | 'running'>('unknown')
const regs = ref<CoreRegisters | null>(null)
const busy = ref(false)

const dumpStart = ref('0x08000000')
const dumpLen = ref('0x100000')
const dumping = ref(false)
const dumpProgress = computed(() => (flash.progress?.stage === 'dump' ? flash.progress : null))
const lastDump = ref<string | null>(null)

const hexAddr = ref('0x20000000')
const hexLen = ref('256')
const hexWidth = ref<8 | 16 | 32>(8)
const hexData = ref<number[]>([])
const hexBase = ref(0)
const hexLoading = ref(false)
const selectedByte = ref<{ addr: number; value: number } | null>(null)
const editValue = ref('')

const widthOptions = [
  { value: 8 as const, label: '8 bit' },
  { value: 16 as const, label: '16 bit' },
  { value: 32 as const, label: '32 bit' },
]

const rows = computed(() => {
  const out: { addr: number; bytes: number[] }[] = []
  for (let i = 0; i < hexData.value.length; i += 16) {
    out.push({ addr: hexBase.value + i, bytes: hexData.value.slice(i, i + 16) })
  }
  return out
})

const fmtAddr = (n: number) => '0x' + n.toString(16).toUpperCase().padStart(8, '0')
const fmtByte = (n: number) => n.toString(16).toUpperCase().padStart(2, '0')
const ascii = (b: number) => (b >= 32 && b < 127 ? String.fromCharCode(b) : '.')

function parseNum(v: string, fallback = 0): number {
  const n = Number(v.trim())
  return Number.isFinite(n) ? n : fallback
}

async function action(a: 'halt' | 'resume' | 'reset_run' | 'reset_halt' | 'poll') {
  busy.value = true
  try {
    const out = await api.targetAction(a)
    if (a === 'halt' || a === 'reset_halt') coreState.value = 'halted'
    else if (a === 'resume' || a === 'reset_run') coreState.value = 'running'
    else coreState.value = out.includes('halted') ? 'halted' : out.includes('running') ? 'running' : 'unknown'
    if (a === 'halt' || a === 'reset_halt' || a === 'poll') await readRegs()
  } catch (e) {
    ui.toast('目标控制失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

async function readRegs() {
  try {
    regs.value = await api.readRegisters()
  } catch (e) {
    ui.toast('读取寄存器失败', 'error', String(e))
  }
}

async function doDump() {
  const start = parseNum(dumpStart.value)
  const len = parseNum(dumpLen.value)
  if (len <= 0) {
    ui.toast('回读长度不合法', 'warn')
    return
  }
  const name = `${(conn.summary?.family ?? 'chip').toLowerCase()}_${start.toString(16)}_${new Date()
    .toISOString()
    .replace(/[:.]/g, '-')
    .slice(0, 19)}.bin`
  const target = await pickSaveFile(name, [{ name: '二进制', extensions: ['bin'] }])
  if (!target) return
  dumping.value = true
  try {
    const path = await api.dumpImage({ path: target, address: start, length: len })
    lastDump.value = path
    ui.toast('回读完成', 'success', path)
  } catch (e) {
    ui.toast('回读失败', 'error', String(e))
  } finally {
    dumping.value = false
  }
}

async function readHex() {
  const addr = parseNum(hexAddr.value)
  const len = Math.max(16, Math.min(4096, parseNum(hexLen.value, 256)))
  hexLoading.value = true
  try {
    const r = await api.readMemory(addr, len, hexWidth.value)
    hexData.value = r.data
    hexBase.value = r.address
  } catch (e) {
    ui.toast('读取内存失败', 'error', String(e))
  } finally {
    hexLoading.value = false
  }
}

function pickByte(addr: number, value: number) {
  selectedByte.value = { addr, value }
  editValue.value = fmtByte(value)
}

async function commitByte() {
  if (!selectedByte.value) return
  const v = parseInt(editValue.value.replace(/^0x/i, ''), 16)
  if (!Number.isFinite(v) || v < 0 || v > 255) {
    ui.toast('不是合法字节', 'warn')
    return
  }
  try {
    await api.writeMemory(selectedByte.value.addr, v, 8)
    const idx = selectedByte.value.addr - hexBase.value
    if (idx >= 0 && idx < hexData.value.length) hexData.value[idx] = v
    ui.toast('已写入', 'success', `${fmtAddr(selectedByte.value.addr)} ← 0x${fmtByte(v)}`)
    selectedByte.value = null
  } catch (e) {
    ui.toast('写入失败', 'error', String(e))
  }
}

function exportHex() {
  const text = rows.value
    .map((r) => `${fmtAddr(r.addr)}  ${r.bytes.map(fmtByte).join(' ').padEnd(47)}  ${r.bytes.map(ascii).join('')}`)
    .join('\n')
  const blob = new Blob([text], { type: 'text/plain;charset=utf-8' })
  const a = document.createElement('a')
  a.href = URL.createObjectURL(blob)
  a.download = `hexdump_${hexBase.value.toString(16)}.txt`
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 2000)
}

const regList = computed(() => {
  const r = regs.value
  if (!r) return []
  return [
    { k: 'SP', v: r.sp },
    { k: 'PC', v: r.pc },
    { k: 'LR', v: r.lr },
    { k: 'xPSR', v: r.xpsr },
    { k: 'CFSR', v: r.cfsr },
    { k: 'HFSR', v: r.hfsr },
  ]
})
</script>

<template>
  <div class="view">
    <header class="page-head">
      <div>
        <h1 class="ts-headline-small-emph">回读备份与轻量速查</h1>
        <p class="ts-body-small muted">不做源码级单步调试。这里只解决现场最急的几件事：备份、停/跑、看 PC 跑哪去了。</p>
      </div>
      <span class="chip" :class="coreState === 'halted' ? 'chip--primary' : coreState === 'running' ? 'chip--success' : ''">
        {{ coreState === 'halted' ? 'HALTED' : coreState === 'running' ? 'RUNNING' : 'UNKNOWN' }}
      </span>
    </header>

    <section class="card">
      <div class="target-bar">
        <div class="row" style="gap: 10px">
          <Icon name="target" :size="18" />
          <h3 class="section-title">目标控制</h3>
        </div>
        <div class="btn-row">
          <button class="btn btn-tonal btn-sm" :disabled="!conn.connected || busy" @click="action('halt')">
            <Icon name="pause" :size="16" /> Halt
          </button>
          <button class="btn btn-tonal btn-sm" :disabled="!conn.connected || busy" @click="action('resume')">
            <Icon name="play" :size="16" /> Resume
          </button>
          <button class="btn btn-tonal btn-sm" :disabled="!conn.connected || busy" @click="action('reset_run')">
            <Icon name="power" :size="16" /> Reset Run
          </button>
          <button class="btn btn-tonal btn-sm" :disabled="!conn.connected || busy" @click="action('reset_halt')">
            <Icon name="target" :size="16" /> Reset Halt
          </button>
          <button class="btn btn-outline btn-sm" :disabled="!conn.connected || busy" @click="action('poll')">
            <Icon name="refresh" :size="16" /> Poll
          </button>
        </div>
      </div>

      <div class="reg-grid">
        <div v-for="r in regList" :key="r.k" class="reg">
          <span class="reg-k">{{ r.k }}</span>
          <span class="reg-v mono selectable">{{ r.v ?? '—' }}</span>
        </div>
        <div v-if="!regList.length" class="reg-empty tiny muted">
          点一下 Halt 或 Poll，顺带把 SP / PC / LR / xPSR / CFSR / HFSR 读回来。
        </div>
      </div>
    </section>

    <div class="grid-2">
      <section class="card">
        <div class="section-head">
          <div>
            <h3 class="section-title"><Icon name="download" :size="17" /> 固件回读备份</h3>
            <p class="section-sub">命名自动带上芯片名、基址和时间戳。</p>
          </div>
        </div>
        <div class="two-fields">
          <div class="field">
            <label class="field-label">起始地址</label>
            <input v-model="dumpStart" class="input mono" spellcheck="false" />
          </div>
          <div class="field">
            <label class="field-label">长度</label>
            <input v-model="dumpLen" class="input mono" spellcheck="false" />
          </div>
        </div>
        <div class="row" style="margin-top: 12px">
          <button class="btn btn-filled" :disabled="!conn.connected || dumping" @click="doDump">
            <Icon name="download" :size="17" /> {{ dumping ? '回读中…' : '整片 / 区间回读' }}
          </button>
          <span v-if="lastDump" class="tiny mono muted truncate selectable" :title="lastDump">{{ lastDump }}</span>
        </div>
        <div v-if="dumpProgress" class="bar" style="margin-top: 12px">
          <span :style="{ width: dumpProgress.percent + '%' }" />
        </div>
      </section>

      <section class="card">
        <div class="section-head">
          <h3 class="section-title"><Icon name="info" :size="17" /> 现场判断小抄</h3>
        </div>
        <ul class="cheat">
          <li><span class="mono">PC</span> 落在 0x0000_0000 附近 → 向量表没搬或启动地址错</li>
          <li><span class="mono">SP</span> 不在 RAM 区间 → 链接脚本/启动文件不匹配</li>
          <li><span class="mono">CFSR</span> 非 0 → 先看 bit 0–7（MemManage）与 bit 8–15（BusFault）</li>
          <li><span class="mono">HFSR</span> bit 30 = FORCED → 某个 fault 被升级成 HardFault</li>
        </ul>
      </section>
    </div>

    <section class="card">
      <div class="section-head">
        <div>
          <h3 class="section-title"><Icon name="memory" :size="17" /> Hex Inspector</h3>
          <p class="section-sub">16 字节对齐，点任意字节可改（mww）；只改这一字节，不做花活。</p>
        </div>
        <div class="row">
          <button class="icon-btn sm" title="导出当前视图" @click="exportHex"><Icon name="save" :size="16" /></button>
        </div>
      </div>

      <div class="hex-tools">
        <div class="field">
          <label class="field-label">地址</label>
          <input v-model="hexAddr" class="input mono" spellcheck="false" />
        </div>
        <div class="field">
          <label class="field-label">长度</label>
          <input v-model="hexLen" class="input mono" spellcheck="false" />
        </div>
        <div class="field">
          <label class="field-label">宽度</label>
          <SegmentedControl v-model="hexWidth" :options="widthOptions" :glass="false" dense />
        </div>
        <button class="btn btn-tonal" :disabled="!conn.connected || hexLoading" @click="readHex">
          <Icon name="refresh" :size="16" /> {{ hexLoading ? '读取中…' : '读取' }}
        </button>
      </div>

      <div class="hex-view mono selectable">
        <div v-if="!rows.length" class="hex-empty tiny muted">还没有数据。填地址后点读取。</div>
        <div v-for="r in rows" :key="r.addr" class="hex-row">
          <span class="h-addr">{{ fmtAddr(r.addr) }}</span>
          <span class="h-bytes">
            <button
              v-for="(b, i) in r.bytes"
              :key="i"
              class="h-byte"
              :class="{ zero: b === 0, sel: selectedByte?.addr === r.addr + i }"
              @click="pickByte(r.addr + i, b)"
            >{{ fmtByte(b) }}</button>
          </span>
          <span class="h-ascii">{{ r.bytes.map(ascii).join('') }}</span>
        </div>
      </div>

      <Transition name="pop">
        <div v-if="selectedByte" class="byte-editor">
          <span class="mono tiny">{{ fmtAddr(selectedByte.addr) }}</span>
          <span class="tiny muted">当前 0x{{ fmtByte(selectedByte.value) }}</span>
          <input v-model="editValue" class="input mono" style="width: 90px; height: 34px" spellcheck="false" @keyup.enter="commitByte" />
          <button class="btn btn-filled btn-sm" @click="commitByte">写入</button>
          <button class="btn btn-text btn-sm" @click="selectedByte = null">取消</button>
        </div>
      </Transition>
    </section>
  </div>
</template>

<style scoped>
.view {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding-bottom: 120px;
  container-type: inline-size;
}
.page-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}
.target-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  flex-wrap: wrap;
  margin-bottom: 14px;
}
.btn-row {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}
.reg-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 8px;
}
.reg {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 9px 12px;
  border-radius: 12px;
  background: var(--md-sys-color-surface-container-highest);
}
.reg-k {
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.8px;
  color: var(--md-sys-color-on-surface-variant);
}
.reg-v {
  font-size: 12.5px;
}
.reg-empty {
  grid-column: 1 / -1;
  padding: 8px 2px;
}
.grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 18px;
}
.two-fields {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.bar {
  height: 6px;
  border-radius: 9999px;
  background: var(--md-sys-color-surface-container-high);
  overflow: hidden;
}
.bar span {
  display: block;
  height: 100%;
  background: var(--md-sys-color-primary);
}
.cheat {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.cheat li {
  font-size: 12.5px;
  line-height: 1.5;
  color: var(--md-sys-color-on-surface-variant);
}
.hex-tools {
  display: flex;
  align-items: flex-end;
  gap: 12px;
  flex-wrap: wrap;
  margin-bottom: 14px;
}
.hex-tools .field {
  min-width: 130px;
  flex: 1 1 130px;
}
.hex-view {
  font-size: 12px;
  line-height: 1.75;
  background: var(--md-sys-color-surface-container-highest);
  border-radius: 12px;
  padding: 10px 12px;
  overflow-x: auto;
  max-height: 420px;
  overflow-y: auto;
}
.hex-row {
  display: flex;
  gap: 14px;
  white-space: nowrap;
}
.h-addr {
  color: var(--md-sys-color-primary);
  font-weight: 600;
  flex: none;
}
.h-bytes {
  display: flex;
  gap: 1px;
  flex: none;
}
.h-byte {
  width: 22px;
  text-align: center;
  border-radius: 3px;
  font-family: inherit;
  font-size: 11.5px;
  color: var(--md-sys-color-on-surface);
  padding: 0;
}
.h-byte:hover {
  background: color-mix(in srgb, var(--md-sys-color-primary) 22%, transparent);
}
.h-byte.zero {
  color: var(--md-sys-color-on-surface-variant);
  opacity: 0.55;
}
.h-byte.sel {
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
  opacity: 1;
}
.h-ascii {
  color: var(--md-sys-color-on-surface-variant);
  letter-spacing: 0.5px;
}
.hex-empty {
  padding: 14px;
}
.byte-editor {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 10px;
  padding: 8px 12px;
  border-radius: 12px;
  background: var(--md-sys-color-surface-container);
  flex-wrap: wrap;
}
@container (max-width: 820px) {
  .grid-2 {
    grid-template-columns: 1fr;
  }
}
</style>
