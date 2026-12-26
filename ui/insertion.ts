import { pitchedSigns } from './summary'
import { lineGap, noteWidth } from './greciliae'
import { noteY, type layout } from './layout'
import {
  type Group,
  groupControls,
  positions,
  type Insertion,
  simpleShapes,
  type Tool,
} from './model'

type System = ReturnType<typeof layout>['systems'][number]
type Anchor = { x: number; group: number; anchor: number | null; bar?: number }
type Slot = Anchor & { after: boolean }

/** Com `groups`, as barras dentro de uma sílaba também recebem notas dos dois lados. */
export function slotsFor(row: System, groups?: Group[]): Slot[] {
  const anchors: Anchor[] = []
  for (const col of row.columns) {
    const start = anchors.length
    const group = col.glyphs.some((g) => g.symbol.kind === 'note') && groups?.[col.index]
    for (const g of col.glyphs) {
      if (group && g.symbol.kind === 'division') {
        const bar = groupControls(group).indexOf(g.symbol)
        if (bar >= 0)
          anchors.push({ x: col.x + g.x * row.stretch, group: col.index, anchor: null, bar })
      } else if (g.symbol.kind === 'note') {
        anchors.push({ x: col.x + g.x * row.stretch, group: col.index, anchor: g.symbol.index })
      }
    }
    if (anchors.length === start && (col.lyric || !col.glyphs.length)) {
      anchors.push({ x: col.x, group: col.index, anchor: null })
    }
  }
  const width = noteWidth * row.stretch
  if (!anchors.length) {
    // Só há sinais de controle, por exemplo a barra final.
    const col = row.columns[0]
    return [{ x: col.x - width, group: col.index, anchor: null, after: false }]
  }
  const slots: Slot[] = []
  for (const [i, current] of anchors.entries()) {
    if (current.anchor === null && current.bar === undefined) {
      slots.push({ ...current, after: false })
      continue
    }
    // Duas sílabas preservam alvos distintos. Dentro de um pes vertical,
    // o centro da coluna é a posição entre a nota inferior e a superior.
    for (const sign of [-1, 1]) {
      const neighbor = anchors[i + sign]
      const gap = neighbor ? Math.abs(neighbor.x - current.x) : Infinity
      const offset = Math.min(width, gap / (neighbor?.group === current.group ? 2 : 3))
      const x = current.x + sign * offset
      if (slots.at(-1)?.x !== x) slots.push({ ...current, x, after: sign > 0 })
    }
  }
  return slots
}

export function snap(row: System, slots: Slot[], lines: number, x: number, y: number, shape: Tool) {
  if (x < row.left || x > row.right) return
  const step = Math.round((2 * (row.y - y)) / lineGap) + 2 * lines + 1
  if (step < 0 || step > 2 * lines + 4) return
  const position = positions[step]
  const edge = (a: Slot) =>
    !slots.some((other) => other.group === a.group && (a.after ? other.x > a.x : other.x < a.x))
  const choices = shape === 'break' || shape === 'ragged' ? slots.filter(edge) : slots
  if (!choices.length) return
  const nearest = choices.reduce((a, b) => (Math.abs(x - b.x) < Math.abs(x - a.x) ? b : a))
  const { group, anchor, after, bar } = nearest
  const slot: Insertion = { group, anchor, after, position, shape }
  if (bar !== undefined) slot.bar = bar
  let offset = noteY(position, lines)
  if (!(shape in simpleShapes) && !(shape in pitchedSigns)) {
    slot.edge = edge(nearest)
    offset = 0
    if (shape === 'c' || shape === 'f' || shape === 'cb') {
      slot.line = Math.min(lines, Math.max(1, lines - Math.round((y - row.y) / lineGap)))
      offset = (lines - slot.line) * lineGap
    }
  }
  return { x: nearest.x, y: row.y + offset, offset, slot }
}
