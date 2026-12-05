import { defineStore } from 'pinia'

export type ViewId = 'overview' | 'erase' | 'inspect' | 'settings'

export type Breakpoint = 'compact' | 'medium' | 'expanded' | 'large' | 'xlarge'

export interface Toast {
  id: number
  message: string
  kind: 'info' | 'success' | 'error' | 'warn'
  detail?: string
}

function measure(width: number): Breakpoint {
  if (width < 600) return 'compact'
  if (width < 840) return 'medium'
  if (width < 1200) return 'expanded'
  if (width < 1600) return 'large'
  return 'xlarge'
}

let toastSeq = 0

export const useUiStore = defineStore('ui', {
  state: () => ({
    view: 'overview' as ViewId,
    width: typeof window !== 'undefined' ? window.innerWidth : 1280,
    railExpanded: false,
    paneWidth: 380,
    paneCollapsed: false,
    consoleOpen: false,
    toasts: [] as Toast[],
  }),
  getters: {
    breakpoint(s): Breakpoint {
      return measure(s.width)
    },
    isCompact(): boolean {
      return this.breakpoint === 'compact'
    },
    isMedium(): boolean {
      return this.breakpoint === 'medium'
    },
    /** 双 Pane（Supporting Pane）从 expanded 起 */
    hasSupportingPane(): boolean {
      return this.breakpoint === 'expanded' || this.breakpoint === 'large' || this.breakpoint === 'xlarge'
    },
    /** Extra-large 允许常驻右侧 Standard Side Sheet */
    canPinSideSheet(): boolean {
      return this.breakpoint === 'xlarge'
    },
    showRail(): boolean {
      return !this.isCompact
    },
    gutter(): number {
      return this.isCompact ? 16 : 24
    },
  },
  actions: {
    setWidth(w: number) {
      this.width = w
    },
    setView(v: ViewId) {
      this.view = v
    },
    toast(message: string, kind: Toast['kind'] = 'info', detail?: string) {
      const id = ++toastSeq
      this.toasts.push({ id, message, kind, detail })
      window.setTimeout(() => this.dismiss(id), kind === 'error' ? 6000 : 3600)
    },
    dismiss(id: number) {
      this.toasts = this.toasts.filter((t) => t.id !== id)
    },
    toggleRail() {
      this.railExpanded = !this.railExpanded
    },
  },
})
