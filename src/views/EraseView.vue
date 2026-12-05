<script setup lang="ts">
import { computed, ref } from 'vue'
import Icon from '@/components/common/Icon.vue'
import MemoryMap from '@/components/flash/MemoryMap.vue'
import GlassDialog from '@/components/common/GlassDialog.vue'
import M3Switch from '@/components/common/M3Switch.vue'
import { useConnectionStore } from '@/stores/connection'
import { useSettingsStore } from '@/stores/settings'
import { useUiStore } from '@/stores/ui'
import * as api from '@/api/tauri'

const conn = useConnectionStore()
const settings = useSettingsStore()
const ui = useUiStore()

const selected = ref<number[]>([])
const addrStart = ref('0x08000000')
const addrLen = ref('0x1000')
const busy = ref(false)
const optionText = ref('')
const obValue = ref('')
const obConfirm = ref(false)

const dialog = ref<null | 'sectors' | 'mass' | 'unlock' | 'ob'>(null)

const family = computed(() => {
  const fam = conn.summary?.family
  if (!fam) return null
  return (
    settings.chips?.families.find(
      (f) => f.id.toLowerCase() === fam.toLowerCase() || f.name.toLowerCase() === fam.toLowerCase(),
    ) ?? null
  )
})

const massCmd = computed(() => family.value?.massErase ?? 'flash erase_sector 0 0 last')
const unlockCmds = computed(() =>
  family.value?.unlock?.length
    ? family.value.unlock
    : ['flash protect 0 0 last off'],
)
const rdpNote = computed(
  () => family.value?.rdpNote ?? '解除读保护通常会触发整片擦除；执行前确认 Flash 里没有唯一副本。',
)

const selectedSize = computed(() => {
  const sectors = conn.flashBanks.flatMap((b) => b.sectors)
  return selected.value.reduce((a, i) => a + (sectors[i]?.size ?? 0), 0)
})

function toggleSector(i: number) {
  selected.value = selected.value.includes(i) ? selected.value.filter((x) => x !== i) : [...selected.value, i]
}

function selectAll() {
  selected.value = conn.flashBanks.flatMap((b) => b.sectors.map((s) => s.index))
}

function clearSel() {
  selected.value = []
}

async function doEraseSectors() {
  dialog.value = null
  busy.value = true
  try {
    await api.eraseSectors(0, selected.value)
    ui.toast('扇区擦除完成', 'success', `${selected.value.length} 个扇区 · ${(selectedSize.value / 1024).toFixed(0)} KB`)
    selected.value = []
    await conn.refresh()
  } catch (e) {
    ui.toast('扇区擦除失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

async function doEraseAddress() {
  const start = Number(addrStart.value)
  const len = Number(addrLen.value)
  if (!Number.isFinite(start) || !Number.isFinite(len) || len <= 0) {
    ui.toast('地址或长度不合法', 'warn')
    return
  }
  busy.value = true
  try {
    await api.eraseAddress(start, len)
    ui.toast('区间擦除完成', 'success', `0x${start.toString(16).toUpperCase()} · ${(len / 1024).toFixed(1)} KB`)
    await conn.refresh()
  } catch (e) {
    ui.toast('区间擦除失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

async function doMassErase() {
  dialog.value = null
  busy.value = true
  try {
    await api.massErase()
    ui.toast('整片擦除完成', 'success')
    selected.value = []
    await conn.refresh()
  } catch (e) {
    ui.toast('整片擦除失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

async function doUnlock() {
  dialog.value = null
  busy.value = true
  try {
    const msg = await api.unlockFlash()
    ui.toast('解锁命令已执行', 'success', msg.slice(0, 120))
    await conn.refresh()
  } catch (e) {
    ui.toast('解锁失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

async function doRecover() {
  busy.value = true
  ui.toast('进入救砖流程', 'info', '降速 100 kHz → connect_assert_srst → 连接 → 解锁 → 整片擦除')
  try {
    await conn.disconnect()
    conn.patchCfg({ speedKhz: 100, reset: 'connect_under_reset' })
    const chip = await api.recoverBrick({
      ...conn.cfg,
      openocdPath: settings.openocdPath,
      scriptsRoot: settings.scriptsRoot,
    })
    conn.chip = chip
    conn.linkState = 'connected'
    ui.toast('救砖流程走完了', 'success', '重新上电后再试一次烧录')
  } catch (e) {
    ui.toast('救砖失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

async function readOptions() {
  busy.value = true
  try {
    optionText.value = await api.readOptionBytes()
  } catch (e) {
    ui.toast('读取选项字节失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

async function writeOptions() {
  dialog.value = null
  obConfirm.value = false
  busy.value = true
  try {
    const msg = await api.writeOptionBytes(obValue.value)
    ui.toast('选项字节已写入', 'success', msg.slice(0, 120))
  } catch (e) {
    ui.toast('写入选项字节失败', 'error', String(e))
  } finally {
    busy.value = false
  }
}

const fmtAddr = (n: number) => '0x' + n.toString(16).toUpperCase().padStart(8, '0')
</script>

<template>
  <div class="view">
    <header class="page-head">
      <div>
        <h1 class="ts-headline-small-emph">擦除、保护解除与救砖</h1>
        <p class="ts-body-small muted">所有危险动作都要过一次液态玻璃确认 —— 不是走过场，是要你真的看清地址。</p>
      </div>
      <div class="row">
        <span class="chip" :class="conn.connected ? 'chip--primary' : ''">
          <span class="dot" :class="{ live: conn.connected }" />
          {{ conn.connected ? (conn.summary?.family ?? '已连接') : '未连接' }}
        </span>
        <span v-if="family" class="chip mono">{{ family.name }} 规则</span>
      </div>
    </header>

    <div class="grid-2">
      <section class="card">
        <div class="section-head">
          <div>
            <h3 class="section-title"><Icon name="erase" :size="17" /> 按扇区擦除</h3>
            <p class="section-sub">在色带上点选要抹掉的扇区，保护位会单独标出来。</p>
          </div>
          <div class="row">
            <button class="btn btn-text btn-sm" @click="selectAll">全选</button>
            <button class="btn btn-text btn-sm" @click="clearSel">清空</button>
          </div>
        </div>

        <MemoryMap
          :base="conn.flashBase"
          :size="conn.flashSize || 0x100000"
          :banks="conn.flashBanks"
          :segments="[]"
          :selected="selected"
          selectable
          @toggle-sector="toggleSector"
        />

        <div class="sel-summary">
          <div>
            <div class="tiny muted">已选扇区</div>
            <div class="ts-title-medium mono">{{ selected.length }} 个</div>
          </div>
          <div>
            <div class="tiny muted">合计大小</div>
            <div class="ts-title-medium mono">{{ (selectedSize / 1024).toFixed(0) }} KB</div>
          </div>
          <div class="grow" />
          <button class="btn btn-danger-tonal" :disabled="!selected.length || !conn.connected || busy" @click="dialog = 'sectors'">
            <Icon name="erase" :size="17" /> 擦除选中扇区
          </button>
        </div>
      </section>

      <section class="card">
        <div class="section-head">
          <h3 class="section-title"><Icon name="target" :size="17" /> 按地址区间擦除</h3>
        </div>
        <div class="two-fields">
          <div class="field">
            <label class="field-label">起始地址</label>
            <input v-model="addrStart" class="input mono" spellcheck="false" />
          </div>
          <div class="field">
            <label class="field-label">长度（字节）</label>
            <input v-model="addrLen" class="input mono" spellcheck="false" />
          </div>
        </div>
        <div class="cmd-preview mono tiny">flash erase_address {{ addrStart }} {{ addrLen }}</div>
        <button class="btn btn-tonal" style="margin-top: 12px" :disabled="!conn.connected || busy" @click="doEraseAddress">
          执行区间擦除
        </button>

        <hr class="divider" />

        <h3 class="section-title"><Icon name="warn" :size="17" /> 整片快速擦除</h3>
        <p class="section-sub" style="margin: 4px 0 10px">
          优先走芯片规则里的硬件 Mass Erase；匹配不到才回退到 <span class="mono">flash erase_sector 0 0 last</span>。
        </p>
        <div class="cmd-preview mono tiny">{{ massCmd }}</div>
        <button class="btn btn-danger-tonal" style="margin-top: 12px" :disabled="!conn.connected || busy" @click="dialog = 'mass'">
          <Icon name="bolt" :size="17" /> 整片擦除
        </button>
      </section>
    </div>

    <div class="grid-2">
      <section class="card">
        <div class="section-head">
          <div>
            <h3 class="section-title"><Icon name="unlock" :size="17" /> 读 / 写保护解除</h3>
            <p class="section-sub">按 chips.json 家族规则来，不猜。</p>
          </div>
          <span v-if="family" class="chip chip--error">高危</span>
        </div>
        <ul class="cmd-list">
          <li v-for="c in unlockCmds" :key="c" class="mono tiny">{{ c }}</li>
        </ul>
        <p class="risk-note">{{ rdpNote }}</p>
        <button class="btn btn-danger" :disabled="!conn.connected || busy" @click="dialog = 'unlock'">
          <Icon name="unlock" :size="17" /> 解除保护
        </button>
      </section>

      <section class="card">
        <div class="section-head">
          <div>
            <h3 class="section-title"><Icon name="shield" :size="17" /> 一键救砖</h3>
            <p class="section-sub">芯片被锁、连不上、刚被 RDP 挡住时走这条。</p>
          </div>
        </div>
        <ol class="steps">
          <li><span class="num">1</span> 断开当前会话，清掉旧状态</li>
          <li><span class="num">2</span> SWD 降速到 <span class="mono">100 kHz</span></li>
          <li><span class="num">3</span> 强制 <span class="mono">connect_assert_srst</span> 下连接</li>
          <li><span class="num">4</span> 解锁 → 整片擦除 → 重新上电</li>
        </ol>
        <button class="btn btn-filled" style="margin-top: 14px" :disabled="busy" @click="doRecover">
          <Icon name="bolt" :size="17" /> 走救砖流程
        </button>
      </section>
    </div>

    <section class="card">
      <div class="section-head">
        <div>
          <h3 class="section-title"><Icon name="file" :size="17" /> 选项字节（Option Bytes）</h3>
          <p class="section-sub">先读后写。写入前会再确认一次，并把写入命令留在控制台。</p>
        </div>
        <button class="btn btn-tonal btn-sm" :disabled="!conn.connected || busy" @click="readOptions">
          <Icon name="refresh" :size="15" /> 读取
        </button>
      </div>
      <pre v-if="optionText" class="ob-pre mono selectable">{{ optionText }}</pre>
      <div v-else class="ob-empty tiny muted">还没有读。点「读取」拉一份当前值。</div>

      <div class="ob-write">
        <div class="field grow">
          <label class="field-label">写入参数（按芯片家族语法）</label>
          <input v-model="obValue" class="input mono" placeholder="例如 0xAA 0x03" spellcheck="false" />
        </div>
        <button class="btn btn-danger-tonal" :disabled="!conn.connected || !obValue.trim() || busy" @click="dialog = 'ob'">
          写入
        </button>
      </div>
    </section>

    <GlassDialog
      :open="dialog === 'sectors'"
      title="擦除选中的扇区？"
      :message="`即将执行 flash erase_sector 0 ${selected.join(' ')}`"
      :risk="`${selected.length} 个扇区，共 ${(selectedSize / 1024).toFixed(0)} KB。擦除不可撤销。`"
      confirm-label="擦除"
      @cancel="dialog = null"
      @confirm="doEraseSectors"
    />
    <GlassDialog
      :open="dialog === 'mass'"
      title="整片擦除？"
      :message="massCmd"
      risk="整片 Flash 会被清空：包括 Bootloader、标定参数和出厂信息。确认这里没有唯一副本再继续。"
      require-text="ERASE"
      confirm-label="整片擦除"
      @cancel="dialog = null"
      @confirm="doMassErase"
    />
    <GlassDialog
      :open="dialog === 'unlock'"
      title="解除读 / 写保护？"
      :message="unlockCmds.join('；')"
      :risk="rdpNote"
      confirm-label="解除保护"
      @cancel="dialog = null"
      @confirm="doUnlock"
    />
    <GlassDialog
      :open="dialog === 'ob'"
      title="写入选项字节？"
      :message="`即将写入：${obValue}`"
      risk="选项字节写错可能让芯片锁死或无法启动。写入后通常需要复位或重新上电。"
      confirm-label="写入"
      @cancel="dialog = null"
      @confirm="writeOptions"
    />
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
.grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 18px;
  align-items: start;
}
.sel-summary {
  display: flex;
  align-items: center;
  gap: 24px;
  margin-top: 14px;
}
.two-fields {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}
.cmd-preview {
  margin-top: 10px;
  padding: 8px 10px;
  border-radius: 10px;
  background: var(--md-sys-color-surface-container-highest);
  color: var(--md-sys-color-on-surface-variant);
  overflow-x: auto;
  white-space: nowrap;
}
.cmd-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-bottom: 10px;
}
.cmd-list li {
  padding: 6px 10px;
  border-radius: 8px;
  background: var(--md-sys-color-surface-container-highest);
  color: var(--md-sys-color-error);
}
.risk-note {
  font-size: 12px;
  line-height: 1.6;
  color: var(--md-sys-color-on-surface-variant);
  background: color-mix(in srgb, var(--md-sys-color-error) 9%, transparent);
  border-radius: 12px;
  padding: 10px 12px;
  margin-bottom: 14px;
}
.steps {
  display: flex;
  flex-direction: column;
  gap: 8px;
  counter-reset: step;
}
.steps li {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 13px;
}
.num {
  width: 22px;
  height: 22px;
  flex: none;
  border-radius: 9999px;
  background: var(--md-sys-color-primary-container);
  color: var(--md-sys-color-on-primary-container);
  display: grid;
  place-items: center;
  font-size: 11px;
  font-weight: 700;
}
.ob-pre {
  font-size: 11.5px;
  line-height: 1.6;
  padding: 12px;
  border-radius: 12px;
  background: var(--md-sys-color-surface-container-highest);
  overflow-x: auto;
  margin: 0;
}
.ob-empty {
  padding: 14px;
  border-radius: 12px;
  border: 1px dashed var(--md-sys-color-outline-variant);
}
.ob-write {
  display: flex;
  align-items: flex-end;
  gap: 12px;
  margin-top: 14px;
}
.dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--md-sys-color-outline);
}
.dot.live {
  background: #38d66b;
}
@container (max-width: 820px) {
  .grid-2 {
    grid-template-columns: 1fr;
  }
}
</style>
