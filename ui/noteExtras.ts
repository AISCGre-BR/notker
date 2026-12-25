import { lineGap, noteWidth } from './greciliae'
import type { Note } from './model'
import { shapeNabc } from './nabc'
export function choralSign(note: Note) {
  return (note.extras ?? []).find((t) => t.startsWith('[cs:'))?.slice(4, -1) ?? ''
}
export function nabcChoral(note: Note) {
  const code = note.extras?.find((t) => t.startsWith('[cn:'))?.slice(4, -1)
  return code ? shapeNabc(code, 'gregall', lineGap * 0.65) : undefined
}
export function fixedLedger(note: Note, mm: number, bottom: number, y: number) {
  const measures = (note.extras ?? []).flatMap((t) => {
    const m = /^\[(oll|ull):(0|1|\d+(?:\.\d+)?mm);(\d+(?:\.\d+)?)mm\]$/.exec(t)
    if (!m) return []
    const x1 = m[2] === '0' ? 0 : m[2] === '1' ? -noteWidth / 2 : -parseFloat(m[2]) * mm
    return [{ x1, x2: Number(m[3]) * mm, y: (m[1] === 'oll' ? -lineGap : bottom + lineGap) - y }]
  })
  return measures
}
