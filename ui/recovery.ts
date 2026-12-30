import type { Format } from './model'
export type Recovery = {
  format: Format
  name: string
  text: string
  piece: number
  draft: string | null
  time: number
}
const key = 'notker.recovery.v1'
export function readRecovery(): Recovery | undefined {
  try {
    const r = JSON.parse(localStorage.getItem(key) ?? 'null')
    if (
      r &&
      ['gly', 'gabc', 'notker'].includes(r.format) &&
      typeof r.name === 'string' &&
      typeof r.text === 'string' &&
      Number.isInteger(r.piece) &&
      r.piece >= 0 &&
      (r.draft === null || typeof r.draft === 'string') &&
      typeof r.time === 'number'
    )
      return r
  } catch {
    /* armazenamento indisponível ou uma cópia inválida */
  }
}
export function writeRecovery(value: Recovery) {
  localStorage.setItem(key, JSON.stringify(value))
}
export function clearRecovery() {
  localStorage.removeItem(key)
}
