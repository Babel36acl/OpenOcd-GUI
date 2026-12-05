<script setup lang="ts">
import { computed } from 'vue'
import HeroStatusCard from '@/components/glass/HeroStatusCard.vue'
import ImageQueue from '@/components/flash/ImageQueue.vue'
import MemoryMap from '@/components/flash/MemoryMap.vue'
import Icon from '@/components/common/Icon.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import { useConnectionStore } from '@/stores/connection'
import { useFlashStore } from '@/stores/flash'
import { useUiStore } from '@/stores/ui'

const conn = useConnectionStore()
const flash = useFlashStore()
const ui = useUiStore()

const eraseOptions = [
  { value: 'sectors', label: '按需扇区擦除' },
  { value: 'chip', label: '先整片擦除' },
]

const progressPercent = computed(() =>
  flash.running && flash.progress && flash.progress.stage !== 'dump' ? flash.progress.percent : null,
)

const flashRange = computed(() => ({
  base: conn.flashBase,
  size: conn.flashSize || 0x100000,
}))

const sectorsCount = computed(() => conn.flashBanks.reduce((a, b) => a + b.sectors.length, 0))
</script>

<template>
  <div class="view">
    <HeroStatusCard />

    <div class="grid">
      <div class="col-main">
        <ImageQueue />

        <section class="card map-card">
          <div class="section-head">
            <div>
              <h3 class="section-title"><Icon name="grid" :size="17" /> Flash Memory Map</h3>
              <p class="section-sub">
                {{ conn.connected ? `${conn.flashBanks.length} bank · ${sectorsCount} 扇区 · ${(flashRange.size / 1024).toFixed(0)} KB` : '连接后显示真实扇区与镜像占用' }}
              </p>
            </div>
            <div class="row">
              <SegmentedControl
                v-model="flash.options.eraseMode"
                :options="eraseOptions"
                :glass="false"
                dense
                style="min-width: 240px"
              />
            </div>
          </div>
          <MemoryMap
            :base="flashRange.base"
            :size="flashRange.size"
            :banks="conn.flashBanks"
            :segments="flash.segments"
            :progress="progressPercent"
          />
          <div v-if="flash.progress" class="live-progress">
            <div class="row-between">
              <span class="ts-label-medium">{{ flash.progress.label }}</span>
              <span class="mono tiny">{{ flash.progress.percent }}%<template v-if="flash.progress.kbps"> · {{ flash.progress.kbps }} KB/s</template></span>
            </div>
            <div class="bar"><span :style="{ width: flash.progress.percent + '%' }" /></div>
          </div>
        </section>
      </div>

      <aside class="col-side">
        <section class="card side-card">
          <div class="section-head">
            <h3 class="section-title">扇区分布</h3>
            <span class="chip mono">{{ sectorsCount }}</span>
          </div>
          <div v-if="!conn.flashBanks.length" class="muted tiny pad">
            还没有 flash 信息。连接后自动执行 <span class="mono">flash probe 0</span> 与 <span class="mono">flash info 0</span>。
          </div>
          <div v-else class="bank-list">
            <div v-for="b in conn.flashBanks" :key="b.index" class="bank">
              <div class="row-between">
                <span class="ts-label-large mono">{{ b.name }}</span>
                <span class="tiny mono muted">{{ (b.size / 1024).toFixed(0) }} KB</span>
              </div>
              <div class="sector-grid">
                <span
                  v-for="s in b.sectors"
                  :key="s.index"
                  class="sq"
                  :class="{ prot: s.protected }"
                  :title="`S${s.index} · 0x${s.start.toString(16)} · ${(s.size / 1024).toFixed(0)}KB`"
                />
              </div>
              <div class="tiny muted mono">0x{{ b.base.toString(16).toUpperCase() }} – 0x{{ (b.base + b.size - 1).toString(16).toUpperCase() }}</div>
            </div>
          </div>
        </section>

        <section class="card side-card">
          <div class="section-head">
            <h3 class="section-title">工程便利</h3>
          </div>
          <div class="tips">
            <button class="tip" @click="ui.setView('inspect')">
              <Icon name="download" :size="18" />
              <div>
                <div class="ts-label-large">回读整片备份</div>
                <div class="tiny muted">芯片名_基址_时间戳.bin</div>
              </div>
              <Icon name="chevron" :size="16" class="arrow" />
            </button>
            <button class="tip" @click="ui.setView('erase')">
              <Icon name="unlock" :size="18" />
              <div>
                <div class="ts-label-large">解锁 / 救砖向导</div>
                <div class="tiny muted">降速 + connect_assert_srst</div>
              </div>
              <Icon name="chevron" :size="16" class="arrow" />
            </button>
            <button class="tip" @click="ui.consoleOpen = !ui.consoleOpen">
              <Icon name="terminal" :size="18" />
              <div>
                <div class="ts-label-large">看 Tcl 回显</div>
                <div class="tiny muted">每条 GUI 操作都能抄成命令</div>
              </div>
              <Icon name="chevron" :size="16" class="arrow" />
            </button>
          </div>
        </section>
      </aside>
    </div>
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
.grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 300px;
  gap: 18px;
  align-items: start;
}
.col-main,
.col-side {
  display: flex;
  flex-direction: column;
  gap: 18px;
  min-width: 0;
}
.map-card {
  padding: 18px;
}
.live-progress {
  margin-top: 14px;
  display: flex;
  flex-direction: column;
  gap: 6px;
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
  border-radius: inherit;
  background: var(--md-sys-color-primary);
  transition: width 220ms linear;
}
.side-card {
  padding: 16px;
}
.bank-list {
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.bank {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.sector-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 3px;
}
.sq {
  width: 12px;
  height: 12px;
  border-radius: 3px;
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 16%, transparent);
}
.sq.prot {
  background: var(--md-sys-color-error);
  opacity: 0.75;
}
.pad {
  padding: 10px 0;
  line-height: 1.6;
}
.tips {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.tip {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px;
  border-radius: 14px;
  text-align: left;
  color: var(--md-sys-color-on-surface);
  transition: background-color 140ms;
}
.tip:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 6%, transparent);
}
.tip > .icon:first-child {
  color: var(--md-sys-color-primary);
}
.tip .arrow {
  margin-left: auto;
  opacity: 0.4;
}
@container (max-width: 980px) {
  .grid {
    grid-template-columns: minmax(0, 1fr);
  }
  .col-side {
    flex-direction: row;
    flex-wrap: wrap;
  }
  .col-side > * {
    flex: 1 1 280px;
  }
}
@container (max-width: 620px) {
  .col-side {
    flex-direction: column;
  }
}
</style>
