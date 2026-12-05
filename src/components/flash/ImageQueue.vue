<script setup lang="ts">
import { computed } from 'vue'
import Icon from '@/components/common/Icon.vue'
import { useFlashStore } from '@/stores/flash'
import { useUiStore } from '@/stores/ui'
import { pickOpenFiles } from '@/api/tauri'
import type { ImageJob } from '@/api/types'

const flash = useFlashStore()
const ui = useUiStore()

const fmtSize = (n: number) =>
  n >= 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(2)} MB` : n >= 1024 ? `${(n / 1024).toFixed(1)} KB` : `${n} B`
const fmtAddr = (n: number | null) => (n == null ? '' : '0x' + n.toString(16).toUpperCase().padStart(8, '0'))

function parseAddr(v: string): number | null {
  const t = v.trim()
  if (!t) return null
  const n = Number(t.startsWith('0x') || t.startsWith('0X') ? t : '0x' + t)
  return Number.isFinite(n) ? n : null
}

function onAddr(img: ImageJob, ev: Event) {
  flash.setBase(img.id, parseAddr((ev.target as HTMLInputElement).value))
}

async function addFiles() {
  const paths = await pickOpenFiles([
    { name: '固件镜像', extensions: ['elf', 'hex', 'bin', 'srec', 'ihex'] },
  ])
  await flash.addPaths(paths)
}

const total = computed(() => flash.enabledImages.reduce((a, b) => a + b.size, 0))
</script>

<template>
  <div
    class="queue"
    :class="{ 'queue--drag': flash.dragOver }"
    @dragover.prevent="flash.dragOver = true"
    @dragleave="flash.dragOver = false"
    @drop.prevent="flash.dragOver = false"
  >
    <div class="q-head">
      <div class="row" style="gap: 10px">
        <h3 class="ts-title-small">烧录队列</h3>
        <span class="chip mono">{{ flash.enabledImages.length }} / {{ flash.images.length }}</span>
        <span v-if="total" class="tiny muted mono">{{ fmtSize(total) }}</span>
      </div>
      <div class="row">
        <button class="btn btn-text btn-sm" @click="flash.clear()" :disabled="!flash.images.length">
          <Icon name="trash" :size="15" /> 清空
        </button>
        <button class="btn btn-tonal btn-sm" @click="addFiles">
          <Icon name="plus" :size="16" /> 添加镜像
        </button>
      </div>
    </div>

    <div v-if="!flash.images.length" class="empty">
      <Icon name="upload" :size="28" />
      <p class="ts-body-medium">把 .elf / .hex / .bin / .srec 拖进来，或者点「添加镜像」</p>
      <p class="tiny muted">多段烧录就一次加齐：Bootloader、App、参数表各占一行。</p>
    </div>

    <TransitionGroup v-else name="row" tag="div" class="rows">
      <div
        v-for="img in flash.images"
        :key="img.id"
        class="q-row"
        :class="{ disabled: !img.enabled, updated: flash.updatedIds.includes(img.id) }"
      >
        <button class="check" :class="{ on: img.enabled }" :aria-pressed="img.enabled" @click="flash.toggle(img.id)">
          <Icon v-if="img.enabled" name="check" :size="13" :stroke="2.6" />
        </button>

        <div class="file">
          <div class="row" style="gap: 6px">
            <span class="fname truncate">{{ img.name }}</span>
            <span v-if="flash.updatedIds.includes(img.id)" class="chip chip--primary tiny-chip">固件已更新</span>
          </div>
          <span class="fpath truncate mono" :title="img.path">{{ img.path }}</span>
        </div>

        <div class="addr">
          <input
            class="input mono addr-input"
            :value="fmtAddr(img.baseAddress)"
            :placeholder="img.name.toUpperCase().endsWith('.BIN') ? '基地址' : '随镜像'"
            spellcheck="false"
            @change="onAddr(img, $event)"
          />
          <span class="tiny muted mono">{{ fmtSize(img.size) }}</span>
        </div>

        <div class="sums">
          <span class="tiny mono selectable">CRC {{ img.crc32 }}</span>
          <span class="tiny mono muted selectable">SHA {{ img.sha256.slice(0, 10) }}…</span>
        </div>

        <div class="ops">
          <button class="icon-btn sm" title="校验这一个镜像（不改写 Flash）" @click="flash.verifyOne(img.id)">
            <Icon name="check" :size="16" />
          </button>
          <button class="icon-btn sm" title="移除" @click="flash.remove(img.id)">
            <Icon name="close" :size="16" />
          </button>
        </div>
      </div>
    </TransitionGroup>

    <div v-if="flash.hasConflicts" class="conflict">
      <Icon name="warn" :size="16" />
      <div>
        <div class="ts-label-large">检测到地址区间重叠</div>
        <div v-for="(c, i) in flash.conflicts" :key="i" class="tiny mono">
          {{ c.a }} 与 {{ c.b }} 在 0x{{ c.from.toString(16).toUpperCase() }} – 0x{{ c.to.toString(16).toUpperCase() }} 冲突
        </div>
      </div>
    </div>

    <div class="q-foot">
      <button class="btn btn-text btn-sm" :class="{ active: flash.watchMode }" @click="flash.toggleWatch()">
        <Icon :name="flash.watchMode ? 'check' : 'clock'" :size="15" />
        {{ flash.watchMode ? '监听中 · 编译产物一变就提示' : '监听固件文件变更' }}
      </button>
      <div class="row" style="gap: 14px">
        <label class="opt"><input v-model="flash.options.verify" type="checkbox" /> 烧录后校验</label>
        <label class="opt"><input v-model="flash.options.resetAfter" type="checkbox" /> 完成后复位运行</label>
      </div>
    </div>
  </div>
</template>

<style scoped>
.queue {
  border-radius: 20px;
  background: var(--md-sys-color-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  transition: box-shadow 160ms, border-color 160ms;
  border: 1px dashed transparent;
}
.queue--drag {
  border-color: var(--md-sys-color-primary);
  box-shadow: inset 0 0 0 1px var(--md-sys-color-primary),
    0 0 0 6px color-mix(in srgb, var(--md-sys-color-primary) 10%, transparent);
}
.q-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px;
}
.q-head h3 {
  white-space: nowrap;
}
.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 30px 12px;
  color: var(--md-sys-color-on-surface-variant);
  text-align: center;
}
.empty .icon {
  color: var(--md-sys-color-primary);
  opacity: 0.8;
}
.rows {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.q-row {
  display: grid;
  grid-template-columns: 26px minmax(0, 1.6fr) 130px 118px auto;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border-radius: 14px;
  background: var(--md-sys-color-surface-container);
  transition: opacity 160ms, background-color 160ms;
}
.q-row.disabled {
  opacity: 0.45;
}
.q-row.updated {
  background: color-mix(in srgb, var(--md-sys-color-primary) 12%, var(--md-sys-color-surface-container));
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--md-sys-color-primary) 45%, transparent);
}
.check {
  width: 22px;
  height: 22px;
  border-radius: 7px;
  border: 2px solid var(--md-sys-color-outline);
  display: grid;
  place-items: center;
  color: var(--md-sys-color-on-primary);
  transition: background-color 160ms, border-color 160ms;
}
.check.on {
  background: var(--md-sys-color-primary);
  border-color: var(--md-sys-color-primary);
}
.file {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}
.fname {
  font-size: 13px;
  font-weight: 600;
}
.fpath {
  font-size: 10px;
  color: var(--md-sys-color-on-surface-variant);
  opacity: 0.8;
}
.tiny-chip {
  height: 18px;
  padding: 0 7px;
  font-size: 9.5px;
}
.addr {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.addr-input {
  height: 32px;
  padding: 0 8px;
  font-size: 11px;
  border-radius: 8px;
}
.sums {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}
.sums .tiny {
  font-size: 9.5px;
  white-space: nowrap;
}
.ops {
  display: flex;
  gap: 2px;
}
.conflict {
  display: flex;
  gap: 10px;
  padding: 10px 12px;
  border-radius: 12px;
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
}
.q-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px;
  padding-top: 2px;
}
.opt {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: var(--md-sys-color-on-surface-variant);
}
.opt input {
  accent-color: var(--md-sys-color-primary);
  width: 15px;
  height: 15px;
}
.btn-text.active {
  color: var(--md-sys-color-primary);
  background: color-mix(in srgb, var(--md-sys-color-primary) 10%, transparent);
}
.row-enter-active { transition: all 220ms var(--md-sys-motion-spring); }
.row-leave-active { transition: all 160ms ease; }
.row-enter-from, .row-leave-to { opacity: 0; transform: translateY(-6px); }
@media (max-width: 900px) {
  .q-row {
    grid-template-columns: 26px minmax(0, 1fr) 110px auto;
  }
  .sums {
    display: none;
  }
}
</style>
