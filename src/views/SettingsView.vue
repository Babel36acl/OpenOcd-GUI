<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import Icon from '@/components/common/Icon.vue'
import M3Switch from '@/components/common/M3Switch.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import { useSettingsStore } from '@/stores/settings'
import { useUiStore } from '@/stores/ui'
import { useConsoleStore } from '@/stores/console'
import { MONET_PRESETS } from '@/theme/presets'
import { isTauri, pickOpenFiles, readTextFile, tcl } from '@/api/tauri'
import type { MacroDef } from '@/api/types'

const settings = useSettingsStore()
const ui = useUiStore()
const cs = useConsoleStore()

const modeOptions = [
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
  { value: 'system', label: '跟随系统' },
]

const customSeed = ref(settings.seedHex)
const newMacro = ref<MacroDef>({ id: '', name: '', command: '', confirm: false })
const macroError = ref('')
const chipsText = ref('')
const chipsError = ref('')

onMounted(() => {
  if (settings.chips) chipsText.value = JSON.stringify(settings.chips, null, 2)
})

function applyCustomSeed() {
  if (/^#[0-9a-fA-F]{6}$/.test(customSeed.value)) settings.setSeed(customSeed.value)
  else ui.toast('种子色格式不对', 'warn', '要 #RRGGBB')
}

async function chooseOpenocd() {
  const files = await pickOpenFiles([{ name: 'OpenOCD', extensions: ['exe', ''] }])
  if (files[0]) await settings.setOpenocdPath(files[0])
}

async function chooseScripts() {
  if (!isTauri) return
  const { open } = await import('@tauri-apps/plugin-dialog')
  const dir = await open({ directory: true, multiple: false })
  if (typeof dir === 'string') await settings.setScriptsRoot(dir)
}

async function chooseWallpaper() {
  const files = await pickOpenFiles([{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp', 'avif'] }])
  if (files[0]) {
    settings.wallpaper = files[0]
    await settings.persist()
  }
}

async function clearWallpaper() {
  settings.wallpaper = null
  await settings.persist()
}

function addMacro() {
  macroError.value = ''
  if (!newMacro.value.name.trim() || !newMacro.value.command.trim()) {
    macroError.value = '名字和命令都要填'
    return
  }
  settings.upsertMacro({
    id: `macro-${Date.now()}`,
    name: newMacro.value.name.trim(),
    command: newMacro.value.command.trim(),
    confirm: newMacro.value.confirm,
  })
  newMacro.value = { id: '', name: '', command: '', confirm: false }
}

async function runMacro(m: MacroDef) {
  if (m.confirm) {
    const ok = window.confirm(`确定执行宏「${m.name}」？\n\n${m.command}`)
    if (!ok) return
  }
  cs.push('cmd', '> ' + m.command)
  try {
    await tcl(m.command)
  } catch (e) {
    ui.toast('宏执行失败', 'error', String(e))
  }
}

function saveChips() {
  chipsError.value = ''
  try {
    const parsed = JSON.parse(chipsText.value)
    if (!parsed.families || !Array.isArray(parsed.families)) throw new Error('缺少 families 数组')
    void settings.saveChips(parsed)
    ui.toast('chips.json 已保存', 'success', `${parsed.families.length} 个芯片家族`)
  } catch (e) {
    chipsError.value = String(e)
  }
}

function exportChips() {
  const blob = new Blob([chipsText.value], { type: 'application/json' })
  const a = document.createElement('a')
  a.href = URL.createObjectURL(blob)
  a.download = 'chips.json'
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 2000)
}

async function importChips() {
  const files = await pickOpenFiles([{ name: 'chips.json', extensions: ['json'] }])
  if (!files[0]) return
  try {
    chipsText.value = await readTextFile(files[0])
    ui.toast('已导入到编辑框', 'success', '检查后点保存')
  } catch (e) {
    ui.toast('读文件失败', 'error', String(e))
  }
}

const envVersion = computed(() => settings.env?.openocdVersion ?? '未检测')
</script>

<template>
  <div class="view">
    <header class="page-head">
      <div>
        <h1 class="ts-headline-small-emph">宏与环境设置</h1>
        <p class="ts-body-small muted">主题、OpenOCD 路径、芯片规则表、常用 Tcl 宏 —— 都在这一页。</p>
      </div>
    </header>

    <section class="card">
      <div class="section-head">
        <div>
          <h3 class="section-title"><Icon name="sun" :size="17" /> 外观与动态取色</h3>
          <p class="section-sub">种子色生成整套 M3 角色色；明暗两套都由它推出来。</p>
        </div>
      </div>

      <div class="seeds">
        <button
          v-for="p in MONET_PRESETS"
          :key="p.id"
          class="seed"
          :class="{ on: settings.seedHex.toLowerCase() === p.seed.toLowerCase() }"
          @click="settings.setSeed(p.seed)"
        >
          <span class="dot" :style="{ background: p.seed }" />
          <span class="seed-name">{{ p.name }}</span>
          <span class="seed-hint tiny">{{ p.hint }}</span>
          <Icon v-if="settings.seedHex.toLowerCase() === p.seed.toLowerCase()" name="check" :size="16" class="ok" />
        </button>
      </div>

      <div class="row" style="margin-top: 14px; gap: 12px; flex-wrap: wrap">
        <div class="field" style="flex: 0 0 200px">
          <label class="field-label">自定义种子色</label>
          <div class="row">
            <input v-model="customSeed" type="color" class="color-input" />
            <input v-model="customSeed" class="input mono" style="height: 36px" spellcheck="false" />
            <button class="btn btn-tonal btn-sm" @click="applyCustomSeed">应用</button>
          </div>
        </div>
        <div class="field" style="flex: 1 1 240px">
          <label class="field-label">明暗</label>
          <SegmentedControl :model-value="settings.mode" :options="modeOptions" :glass="false" dense @update:model-value="settings.setMode($event as 'light' | 'dark' | 'system')" />
        </div>
      </div>

      <hr class="divider" />

      <div class="setting-row">
        <div>
          <div class="ts-label-large">自定义底层壁纸</div>
          <div class="tiny muted">只铺在 L0 底布，玻璃层和读数区不受影响。</div>
        </div>
        <div class="row">
          <input v-if="settings.wallpaper" v-model.number="settings.wallpaperOpacity" type="range" min="0.15" max="0.85" step="0.05" class="range" />
          <button class="btn btn-tonal btn-sm" @click="chooseWallpaper">选择图片</button>
          <button v-if="settings.wallpaper" class="btn btn-text btn-sm" @click="clearWallpaper">清除</button>
        </div>
      </div>

      <div class="setting-row">
        <div>
          <div class="ts-label-large">导航栏默认展开</div>
          <div class="tiny muted">宽度够的时候把 Rail 展开成文字导航。</div>
        </div>
        <M3Switch :model-value="settings.railExpanded" @update:model-value="settings.railExpanded = $event; settings.persist()" />
      </div>
    </section>

    <section class="card">
      <div class="section-head">
        <div>
          <h3 class="section-title"><Icon name="terminal" :size="17" /> OpenOCD 环境</h3>
          <p class="section-sub">优先用你指定的路径；没指定就扫 PATH 和内置 xPack 目录。</p>
        </div>
        <span class="chip mono">{{ envVersion }}</span>
      </div>

      <div class="field">
        <label class="field-label">openocd 可执行文件</label>
        <div class="row">
          <input :value="settings.openocdPath ?? ''" class="input mono" placeholder="C:/tools/openocd/bin/openocd.exe" spellcheck="false" @change="settings.setOpenocdPath(($event.target as HTMLInputElement).value || null)" />
          <button class="btn btn-tonal btn-sm" :disabled="settings.detecting" @click="chooseOpenocd">浏览</button>
          <button class="btn btn-outline btn-sm" :disabled="settings.detecting" @click="settings.detect()">
            <Icon name="refresh" :size="15" :class="{ spin: settings.detecting }" /> 检测
          </button>
        </div>
      </div>

      <div class="field" style="margin-top: 12px">
        <label class="field-label">scripts 搜索目录（-s）</label>
        <div class="row">
          <input :value="settings.scriptsRoot ?? ''" class="input mono" placeholder="…/share/openocd/scripts" spellcheck="false" @change="settings.setScriptsRoot(($event.target as HTMLInputElement).value || null)" />
          <button class="btn btn-tonal btn-sm" @click="chooseScripts">浏览</button>
        </div>
      </div>

      <div class="setting-row" style="margin-top: 14px">
        <div>
          <div class="ts-label-large">引擎抽象</div>
          <div class="tiny muted">FlashBackend Trait 已就位；OpenOCD 是默认实现，probe-rs 先留接口。</div>
        </div>
        <div class="row">
          <span class="chip chip--primary">OpenOCD · active</span>
          <span class="chip">probe-rs · reserved</span>
        </div>
      </div>
    </section>

    <section class="card">
      <div class="section-head">
        <div>
          <h3 class="section-title"><Icon name="file" :size="17" /> 芯片规则表 chips.json</h3>
          <p class="section-sub">盲测推断、Mass Erase、解锁命令都由它决定。改坏了会影响救砖。</p>
        </div>
        <div class="row">
          <button class="btn btn-text btn-sm" @click="importChips"><Icon name="upload" :size="15" /> 导入</button>
          <button class="btn btn-text btn-sm" @click="exportChips"><Icon name="save" :size="15" /> 导出</button>
          <button class="btn btn-filled btn-sm" @click="saveChips"><Icon name="check" :size="15" /> 保存</button>
        </div>
      </div>
      <div class="chips-path tiny mono muted">{{ settings.chipsFile || '（首次启动时写入用户配置目录）' }}</div>
      <textarea v-model="chipsText" class="input mono chips-editor" spellcheck="false" />
      <div v-if="chipsError" class="err tiny">{{ chipsError }}</div>
    </section>

    <section class="card">
      <div class="section-head">
        <div>
          <h3 class="section-title"><Icon name="bolt" :size="17" /> 自定义 Tcl 宏</h3>
          <p class="section-sub">把常敲的序列做成按钮；高危的勾上确认。</p>
        </div>
      </div>

      <div class="macros">
        <div v-for="m in settings.macros" :key="m.id" class="macro">
          <div class="macro-main">
            <div class="ts-label-large">{{ m.name }}</div>
            <div class="mono tiny muted truncate">{{ m.command }}</div>
          </div>
          <span v-if="m.confirm" class="chip chip--error">需确认</span>
          <button class="btn btn-tonal btn-sm" @click="runMacro(m)">执行</button>
          <button class="icon-btn sm" title="删除" @click="settings.removeMacro(m.id)"><Icon name="trash" :size="15" /></button>
        </div>
        <div v-if="!settings.macros.length" class="tiny muted pad">还没有宏。下面加一条。</div>
      </div>

      <div class="macro-form">
        <input v-model="newMacro.name" class="input" placeholder="宏名字，例如 读取 UID" style="flex: 0 0 160px" />
        <input v-model="newMacro.command" class="input mono" placeholder="Tcl 命令，例如 mdw 0x1FFF7A10 3" style="flex: 1 1 240px" />
        <label class="opt"><input v-model="newMacro.confirm" type="checkbox" /> 执行前确认</label>
        <button class="btn btn-filled btn-sm" @click="addMacro"><Icon name="plus" :size="15" /> 添加</button>
      </div>
      <div v-if="macroError" class="err tiny">{{ macroError }}</div>
    </section>

    <section class="card about">
      <div>
        <div class="ts-title-medium">OpenOCD Studio <span class="mono tiny muted">v0.1.0</span></div>
        <div class="tiny muted" style="line-height: 1.6">
          轻量、全能、高颜值的 OpenOCD 桌面工具。重度单步调试交给专业 IDE；这里负责现场的高频动作：探、烧、擦、解、读。
        </div>
      </div>
      <div class="row">
        <span class="chip mono">Vue 3</span>
        <span class="chip mono">Tauri v2</span>
        <span class="chip mono">nusb</span>
        <span class="chip mono">M3 Expressive</span>
      </div>
    </section>
  </div>
</template>

<style scoped>
.view {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding-bottom: 96px;
  max-width: 1100px;
}
.page-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
}
.seeds {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 10px;
}
.seed {
  display: grid;
  grid-template-columns: 22px 1fr auto;
  grid-template-rows: auto auto;
  gap: 2px 10px;
  align-items: center;
  text-align: left;
  padding: 12px 14px;
  border-radius: 16px;
  background: var(--md-sys-color-surface-container);
  border: 1px solid transparent;
  transition: border-color 160ms, background-color 160ms;
}
.seed:hover {
  background: var(--md-sys-color-surface-container-high);
}
.seed.on {
  border-color: var(--md-sys-color-primary);
  background: color-mix(in srgb, var(--md-sys-color-primary) 9%, var(--md-sys-color-surface-container));
}
.seed .dot {
  grid-row: 1 / 3;
  width: 22px;
  height: 22px;
  border-radius: 9999px;
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.12);
}
.seed-name {
  grid-column: 2;
  grid-row: 1;
  font-size: 13px;
  font-weight: 600;
}
.seed-hint {
  grid-column: 2;
  grid-row: 2;
  color: var(--md-sys-color-on-surface-variant);
}
.seed .ok {
  grid-column: 3;
  grid-row: 1 / 3;
  color: var(--md-sys-color-primary);
}
.color-input {
  width: 44px;
  height: 36px;
  border: 0;
  background: transparent;
  padding: 0;
}
.range {
  width: 90px;
  accent-color: var(--md-sys-color-primary);
}
.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 10px 0;
  flex-wrap: wrap;
}
.chips-path {
  margin-bottom: 8px;
}
.chips-editor {
  height: 300px;
  font-size: 11px;
  line-height: 1.55;
  resize: vertical;
}
.err {
  color: var(--md-sys-color-error);
  margin-top: 8px;
}
.macros {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.macro {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 9px 12px;
  border-radius: 12px;
  background: var(--md-sys-color-surface-container);
}
.macro-main {
  flex: 1;
  min-width: 0;
}
.macro-form {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 12px;
  flex-wrap: wrap;
}
.pad {
  padding: 10px 2px;
}
.opt {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: var(--md-sys-color-on-surface-variant);
  white-space: nowrap;
}
.opt input {
  accent-color: var(--md-sys-color-primary);
}
.about {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 20px;
  flex-wrap: wrap;
}
</style>
