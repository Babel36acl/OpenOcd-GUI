export interface MonetPreset {
  id: string
  name: string
  seed: string
  hint: string
}

/** 四套内置种子色 —— 都由它生成完整 M3 明暗两套角色色 */
export const MONET_PRESETS: MonetPreset[] = [
  { id: 'cyan', name: '极客青蓝', seed: '#00696E', hint: '默认 · 冷调示波器' },
  { id: 'indigo', name: '像素靛蓝', seed: '#4F5BD5', hint: '深夜里的一束逻辑分析' },
  { id: 'sakura', name: '樱花微紫', seed: '#8E5AA8', hint: '示波器上的粉紫余辉' },
  { id: 'amber', name: '工业琥珀', seed: '#B26A00', hint: '车间灯下的老万用表' },
]

export const DEFAULT_SEED = MONET_PRESETS[0].seed
