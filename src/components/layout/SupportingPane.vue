<script setup lang="ts">
import { computed, ref } from 'vue'
import Icon from '@/components/common/Icon.vue'
import ScriptPicker from '@/components/common/ScriptPicker.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import { useConnectionStore } from '@/stores/connection'
import { useSettingsStore } from '@/stores/settings'
import { useUiStore } from '@/stores/ui'
import type { DapBackend, ResetStrategy, Transport } from '@/api/types'

const conn = useConnectionStore()
const settings = useSettingsStore()
const ui = useUiStore()

const customSpeed = ref(false)
const customKhz = ref(conn.cfg.speedKhz)

const speedOptions = [
  { value: 100, label: '100k' },
  { value: 400, label: '400k' },
  { value: 1000, label: '1M' },
  { value: 4000, label: '4M' },
]
const speedValue = computed(() => (speedOptions.some((o) => o.value === conn.cfg.speedKhz) ? conn.cfg.speedKhz : 'custom'))

function setSpeed(v: string | number) {
  if (v === 'custom') {
    customSpeed.value = true
    return
  }
  customSpeed.value = false
  conn.patchCfg({ speedKhz: Number(v) })
}

function applyCustomSpeed() {
  const khz = Math.max(1, Math.min(50000, Number(customKhz.value) || 100))
  conn.patchCfg({ speedKhz: khz })
}

const isDap = computed(() => conn.cfg.interfaceScript.includes('cmsis-dap'))
const transportOptions: { value: Transport; label: string }[] = [
  { value: 'swd', label: 'SWD' },
  { value: 'jtag', label: 'JTAG' },
  { value: 'dapdirect_swd', label: 'DAPDirect' },
]
const dapOptions: { value: DapBackend; label: string }[] = [
  { value: 'auto', label: 'auto' },
  { value: 'hid', label: 'hid' },
  { value: 'usb_bulk', label: 'usb_bulk' },
]
const resetOptions: { value: ResetStrategy; label: string; hint: string }[] = [
  { value: 'normal', label: '常规连接', hint: '普通 attach，不动复位脚' },
  { value: 'connect_under_reset', label: '复位下连接', hint: 'connect_assert_srst，救砖与锁芯片必选' },
  { value: 'sysresetreq', label: '软件系统复位', hint: '用 SYSRESETREQ 软复位内核' },
  { value: 'none', label: '不复位', hint: '完全交给 target 脚本' },
]

const probeValue = computed({
  get: () => conn.cfg.serial ?? '',
  set: (v: string) => {
    const p = conn.probes.find((x) => x.serial === v) ?? null
    conn.selectProbe(p)
  },
})

const targetLabel = (p: { vendor: string | null; product: string | null; serial: string | null }) =>
  `${p.product ?? p.vendor ?? '未知设备'}${p.serial ? ' · ' + p.serial : ''}`

const flashLabel = computed(() => {
  const n = conn.flashSize
  if (!n) return '—'
  return n >= 1024 * 1024 ? `${(n / 1024 / 1024).toFixed(n % (1024 * 1024) ? 1 : 0)} MB` : `${(n / 1024).toFixed(0)} KB`
})

const connecting = computed(() => conn.connecting)
</script>

<template>
  <aside class="supporting">
    <div class="scroll">
      <section class="block">
        <div class="block-head">
          <h2 class="ts-title-small">探针与目标</h2>
          <button class="icon-btn sm" title="重新扫描 USB 与脚本目录" :disabled="conn.scanning" @click="conn.scanProbes(); conn.loadScripts()">
            <Icon name="refresh" :size="17" :class="{ spin: conn.scanning }" />
          </button>
        </div>

        <div class="field">
          <label class="field-label">调试器（USB）</label>
          <select v-model="probeValue" class="select">
            <option value="">不绑定序列号</option>
            <option v-for="p in conn.probes" :key="(p.serial ?? '') + p.address" :value="p.serial ?? ''">
              {{ targetLabel(p) }}
            </option>
          </select>
          <div v-if="conn.scanning" class="tiny muted">正在扫描 USB 总线…</div>
          <div v-else-if="!conn.probes.length" class="tiny muted">没发现调试器；也可以先不选，直接连接试试。</div>
        </div>

        <div class="field">
          <label class="field-label">Interface 脚本</label>
          <ScriptPicker
            :model-value="conn.cfg.interfaceScript"
            :options="conn.interfaceScripts"
            @update:model-value="conn.patchCfg({ interfaceScript: $event ?? '' })"
          />
        </div>

        <div v-if="isDap" class="field">
          <label class="field-label">CMSIS-DAP 后端</label>
          <SegmentedControl
            :model-value="conn.cfg.dapBackend"
            :options="dapOptions.map(o => ({ value: o.value, label: o.label }))"
            :glass="false"
            dense
            @update:model-value="conn.patchCfg({ dapBackend: $event as DapBackend })"
          />
          <div class="tiny muted">HID 兼容性最好，usb_bulk 在部分新固件上更快。</div>
        </div>

        <div class="field">
          <label class="field-label">Target 脚本</label>
          <ScriptPicker
            :model-value="conn.cfg.targetScript"
            :options="conn.targetScripts"
            allow-empty
            empty-label="盲测自动探测"
            @update:model-value="conn.patchCfg({ targetScript: $event })"
          />
        </div>

        <div class="field">
          <label class="field-label">传输协议</label>
          <SegmentedControl
            :model-value="conn.cfg.transport"
            :options="transportOptions.map(o => ({ value: o.value, label: o.label }))"
            :glass="false"
            dense
            @update:model-value="conn.patchCfg({ transport: $event as Transport })"
          />
        </div>

        <div class="field">
          <div class="row-between">
            <label class="field-label">SWD / JTAG 速率</label>
            <span class="tiny mono muted">{{ conn.cfg.speedKhz }} kHz</span>
          </div>
          <SegmentedControl
            :model-value="speedValue"
            :options="[...speedOptions, { value: 'custom', label: '自定义' }]"
            @update:model-value="setSpeed"
          />
          <div v-if="customSpeed" class="custom-speed">
            <input v-model.number="customKhz" class="input mono" type="number" min="1" max="50000" @keyup.enter="applyCustomSpeed" />
            <span class="tiny muted">kHz</span>
            <button class="btn btn-tonal btn-sm" @click="applyCustomSpeed">应用</button>
          </div>
        </div>

        <div class="field">
          <label class="field-label">复位策略</label>
          <select v-model="conn.cfg.reset" class="select">
            <option v-for="o in resetOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
          </select>
          <div class="tiny muted">{{ resetOptions.find(o => o.value === conn.cfg.reset)?.hint }}</div>
        </div>

        <button
          v-if="!conn.connected"
          class="btn btn-filled connect-btn"
          :disabled="connecting"
          @click="conn.connect()"
        >
          <Icon v-if="connecting" name="refresh" :size="18" class="spin" />
          <Icon v-else name="bolt" :size="18" />
          {{ connecting ? '正在连接…' : conn.cfg.targetScript ? '连接目标' : '盲测探测并连接' }}
        </button>
        <button v-else class="btn btn-outline connect-btn" @click="conn.disconnect()">
          <Icon name="power" :size="18" />
          断开连接
        </button>
      </section>

      <Transition name="pop">
        <section v-if="conn.connected && conn.summary" class="block chip-block">
          <div class="block-head">
            <h2 class="ts-title-small">芯片摘要</h2>
            <span class="chip chip--primary mono">{{ conn.summary.family ?? 'Unknown' }}</span>
          </div>
          <dl class="kv">
            <dt>内核</dt><dd class="mono selectable">{{ conn.summary.core ?? '—' }}</dd>
            <dt>CPUID</dt><dd class="mono selectable">{{ conn.summary.cpuid ?? '—' }}</dd>
            <dt>IDCODE</dt><dd class="mono selectable">{{ conn.summary.idcode ?? '—' }}</dd>
            <dt>Flash</dt><dd class="mono selectable">{{ flashLabel }}</dd>
            <dt>RDP</dt><dd class="mono selectable">{{ conn.chip?.rdp ?? '—' }}</dd>
          </dl>
          <div v-if="conn.suggestedTarget" class="suggest">
            <div class="tiny">盲测推断出匹配的 target：</div>
            <div class="mono tiny selectable">{{ conn.suggestedTarget }}</div>
            <div class="row" style="margin-top: 8px">
              <button class="btn btn-tonal btn-sm" @click="conn.applySuggestedTarget()">切换并重连</button>
              <button class="btn btn-text btn-sm" @click="conn.suggestedTarget = null">保持当前</button>
            </div>
          </div>
        </section>
      </Transition>

      <section v-if="!conn.connected" class="hint-card">
        <Icon name="info" :size="18" />
        <p class="ts-body-small">
          没把握芯片型号就直接留空 Target 走盲测；连接后会读 CPUID 与 DBGMCU_IDCODE，再给出匹配建议。
        </p>
      </section>

      <div class="env-foot">
        <div class="row-between">
          <span class="tiny muted">OpenOCD</span>
          <button class="tiny link" @click="ui.setView('settings')">更改</button>
        </div>
        <div class="mono tiny truncate selectable" :title="settings.openocdPath ?? ''">
          {{ settings.openocdPath ?? '未检测到可执行文件' }}
        </div>
        <div class="mono tiny truncate muted" :title="settings.scriptsRoot ?? ''">
          {{ settings.scriptsRoot ?? 'scripts 目录未设置' }}
        </div>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.supporting {
  display: flex;
  flex-direction: column;
  min-width: 0;
  background: color-mix(in srgb, var(--md-sys-color-surface-container-low) 55%, transparent);
  overflow: hidden;
}
.scroll {
  flex: 1;
  overflow-y: auto;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 22px;
}
.block {
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.block-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.connect-btn {
  width: 100%;
  height: 48px;
  margin-top: 4px;
}
.custom-speed {
  display: flex;
  align-items: center;
  gap: 8px;
}
.custom-speed .input {
  height: 40px;
  width: 110px;
}
.kv {
  display: grid;
  grid-template-columns: 74px 1fr;
  gap: 8px 10px;
  margin: 0;
  font-size: 12.5px;
}
.kv dt {
  color: var(--md-sys-color-on-surface-variant);
  font-size: 11.5px;
  padding-top: 1px;
}
.kv dd {
  margin: 0;
  font-size: 12px;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.chip-block {
  background: var(--md-sys-color-surface-container);
  border-radius: 18px;
  padding: 16px;
}
.suggest {
  background: color-mix(in srgb, var(--md-sys-color-tertiary) 12%, transparent);
  border-radius: 12px;
  padding: 10px 12px;
}
.hint-card {
  display: flex;
  gap: 10px;
  padding: 14px;
  border-radius: 16px;
  background: color-mix(in srgb, var(--md-sys-color-primary) 8%, transparent);
  color: var(--md-sys-color-on-surface-variant);
  line-height: 1.5;
}
.hint-card .icon {
  color: var(--md-sys-color-primary);
  margin-top: 1px;
}
.env-foot {
  margin-top: auto;
  padding-top: 12px;
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 45%, transparent);
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.link {
  color: var(--md-sys-color-primary);
  font-weight: 500;
}
</style>
