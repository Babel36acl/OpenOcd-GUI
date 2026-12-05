import { defineStore } from 'pinia'
import type { ImageJob, ProgramOptions, ProgressEvent } from '@/api/types'
import * as api from '@/api/tauri'
import { useConnectionStore } from './connection'
import { useConsoleStore } from './console'
import { useUiStore } from './ui'

export interface MapSegment {
  id: string
  name: string
  start: number
  end: number
  kind: 'image' | 'gap'
  color: string
  enabled: boolean
}

let watchTimer: number | null = null
let jobSeq = 0

export const useFlashStore = defineStore('flash', {
  state: () => ({
    images: [] as ImageJob[],
    options: { eraseMode: 'sectors', verify: true, resetAfter: true } as ProgramOptions,
    progress: null as ProgressEvent | null,
    running: false,
    watchMode: false,
    updatedIds: [] as string[],
    dragOver: false,
  }),
  getters: {
    enabledImages: (s) => s.images.filter((i) => i.enabled),
    totalBytes(): number {
      return this.enabledImages.reduce((a, b) => a + b.size, 0)
    },
    /** 区间重叠：只检查带绝对地址的镜像 */
    conflicts(s): { a: string; b: string; from: number; to: number }[] {
      const ranged = s.images.filter((i) => i.enabled && i.baseAddress != null)
      const out: { a: string; b: string; from: number; to: number }[] = []
      for (let i = 0; i < ranged.length; i++) {
        for (let j = i + 1; j < ranged.length; j++) {
          const A = ranged[i]
          const B = ranged[j]
          const a0 = A.baseAddress as number
          const a1 = a0 + A.size
          const b0 = B.baseAddress as number
          const b1 = b0 + B.size
          if (a0 < b1 && b0 < a1) {
            out.push({ a: A.name, b: B.name, from: Math.max(a0, b0), to: Math.min(a1, b1) })
          }
        }
      }
      return out
    },
    hasConflicts(): boolean {
      return this.conflicts.length > 0
    },
    segments(s): MapSegment[] {
      const conn = useConnectionStore()
      const base = conn.flashBase
      const size = conn.flashSize || 0x100000
      const palette = [
        'var(--md-sys-color-primary)',
        'var(--md-sys-color-tertiary)',
        'var(--md-sys-color-secondary)',
        'var(--md-sys-color-error)',
      ]
      return s.images
        .filter((i) => i.baseAddress != null)
        .map((i, n) => ({
          id: i.id,
          name: i.name,
          start: i.baseAddress as number,
          end: (i.baseAddress as number) + i.size,
          kind: 'image' as const,
          color: palette[n % palette.length],
          enabled: i.enabled,
        }))
        .filter((seg) => seg.end > base && seg.start < base + size)
    },
  },
  actions: {
    async addPaths(paths: string[]) {
      const ui = useUiStore()
      if (!paths.length) return
      try {
        const jobs = await api.inspectImages(paths)
        for (const j of jobs) {
          j.id = `img-${Date.now()}-${++jobSeq}`
          // 多段烧录默认给 0x08000000 之外的合理基址，交给用户改
          if (j.baseAddress == null && j.name.toLowerCase().endsWith('.bin')) {
            const conn = useConnectionStore()
            j.baseAddress = conn.flashBase
          }
          this.images.push(j)
        }
        ui.toast(`已加入 ${jobs.length} 个镜像`, 'success')
      } catch (e) {
        ui.toast('读取镜像失败', 'error', String(e))
      }
    },
    remove(id: string) {
      this.images = this.images.filter((i) => i.id !== id)
      this.updatedIds = this.updatedIds.filter((x) => x !== id)
    },
    clear() {
      this.images = []
      this.updatedIds = []
    },
    setBase(id: string, addr: number | null) {
      const img = this.images.find((i) => i.id === id)
      if (img) img.baseAddress = addr
    },
    toggle(id: string) {
      const img = this.images.find((i) => i.id === id)
      if (img) img.enabled = !img.enabled
    },
    async run() {
      const ui = useUiStore()
      const consoleStore = useConsoleStore()
      const conn = useConnectionStore()
      if (!conn.connected) {
        ui.toast('还没有连接目标', 'warn', '先连上探针再烧录')
        return
      }
      if (!this.enabledImages.length) {
        ui.toast('烧录队列是空的', 'warn')
        return
      }
      if (this.hasConflicts) {
        ui.toast('镜像地址重叠', 'error', '先把重叠的区间改开再烧')
        return
      }
      this.running = true
      this.progress = { stage: 'erase', percent: 0, bytesDone: 0, bytesTotal: this.totalBytes, kbps: 0, label: '准备中' }
      try {
        await api.programImages(this.enabledImages, this.options)
        this.updatedIds = []
        ui.toast('烧录完成', 'success', this.options.verify ? '校验通过' : undefined)
      } catch (e) {
        ui.toast('烧录失败', 'error', String(e))
        consoleStore.push('error', String(e))
      } finally {
        this.running = false
        window.setTimeout(() => {
          if (!this.running) this.progress = null
        }, 2400)
      }
    },
    async verifyOne(id: string) {
      const ui = useUiStore()
      const img = this.images.find((i) => i.id === id)
      if (!img) return
      try {
        const out = await api.verifyImage(img.path, img.baseAddress)
        ui.toast('校验通过', 'success', out.slice(0, 80))
      } catch (e) {
        ui.toast('校验失败', 'error', String(e))
      }
    },
    toggleWatch() {
      this.watchMode = !this.watchMode
      if (this.watchMode) {
        this.updatedIds = []
        watchTimer = window.setInterval(() => void this.pollChanges(), 4000)
      } else if (watchTimer) {
        window.clearInterval(watchTimer)
        watchTimer = null
        this.updatedIds = []
      }
    },
    async pollChanges() {
      if (!this.watchMode) return
      for (const img of this.images) {
        try {
          const sum = await api.checksumFile(img.path)
          if (sum.sha256 !== img.sha256 || sum.size !== img.size) {
            img.sha256 = sum.sha256
            img.size = sum.size
            if (!this.updatedIds.includes(img.id)) this.updatedIds.push(img.id)
          }
        } catch {
          /* 编译中途文件可能不可读，忽略这一轮 */
        }
      }
    },
  },
})
