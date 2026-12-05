import { defineStore } from 'pinia'
import type { LogEvent, LogKind } from '@/api/types'

export type ConsoleFilter = 'all' | 'cmd' | 'err'

export interface LogLine extends LogEvent {
  id: number
}

const MAX_LINES = 4000
let seq = 0

export const useConsoleStore = defineStore('console', {
  state: () => ({
    lines: [] as LogLine[],
    filter: 'all' as ConsoleFilter,
    search: '',
    paused: false,
    history: [] as string[],
    historyIndex: -1,
  }),
  getters: {
    visible(s): LogLine[] {
      const q = s.search.trim().toLowerCase()
      return s.lines.filter((l) => {
        if (s.filter === 'cmd' && l.kind !== 'cmd') return false
        if (s.filter === 'err' && l.kind !== 'error' && l.kind !== 'stderr') return false
        if (q && !l.text.toLowerCase().includes(q)) return false
        return true
      })
    },
    errorCount(s): number {
      return s.lines.filter((l) => l.kind === 'error' || l.kind === 'stderr').length
    },
  },
  actions: {
    push(kind: LogKind, text: string, ts?: number) {
      if (this.paused) return
      this.lines.push({ id: ++seq, kind, text, ts: ts ?? Date.now() })
      if (this.lines.length > MAX_LINES) this.lines.splice(0, this.lines.length - MAX_LINES)
    },
    pushEvent(e: LogEvent) {
      this.push(e.kind, e.text, e.ts)
    },
    clear() {
      this.lines = []
    },
    remember(cmd: string) {
      if (!cmd.trim()) return
      if (this.history[this.history.length - 1] !== cmd) this.history.push(cmd)
      if (this.history.length > 200) this.history.shift()
      this.historyIndex = -1
    },
    historyPrev(): string | null {
      if (!this.history.length) return null
      if (this.historyIndex < 0) this.historyIndex = this.history.length - 1
      else this.historyIndex = Math.max(0, this.historyIndex - 1)
      return this.history[this.historyIndex] ?? null
    },
    historyNext(): string | null {
      if (this.historyIndex < 0) return null
      this.historyIndex++
      if (this.historyIndex >= this.history.length) {
        this.historyIndex = -1
        return ''
      }
      return this.history[this.historyIndex] ?? ''
    },
    exportText(): string {
      return this.visible
        .map((l) => `[${new Date(l.ts).toLocaleTimeString('zh-CN', { hour12: false })}] ${prefix(l.kind)}${l.text}`)
        .join('\n')
    },
  },
})

function prefix(k: LogKind): string {
  switch (k) {
    case 'cmd':
      return ''
    case 'stdout':
      return ''
    case 'stderr':
      return '! '
    case 'error':
      return '!! '
    default:
      return '· '
  }
}
