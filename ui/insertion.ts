import { pitchedSigns } from './summary'
import { lineGap, noteWidth } from './greciliae'
import { noteY, type layout } from './layout'
import type { BreakSide } from './preferences'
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
  if (!slots.length) return
  const nearest = slots.reduce((a, b) => (Math.abs(x - b.x) < Math.abs(x - a.x) ? b : a))
  const { group, anchor, after, bar } = nearest
  const slot: Insertion = { group, anchor, after, position, shape }
  if (bar !== undefined) slot.bar = bar
  let offset = noteY(position, lines)
  if (!(shape in simpleShapes) && !(shape in pitchedSigns)) {
    slot.edge = edge(nearest)
    offset = 0
    if (shape === 'c' || shape === 'f' || shape === 'cb' || shape === 'fb') {
      slot.line = Math.min(lines, Math.max(1, lines - Math.round((y - row.y) / lineGap)))
      offset = (lines - slot.line) * lineGap
    }
  }
  return { x: nearest.x, y: row.y + offset, offset, slot }
}

const noteIndexes = (group?: Group) =>
  group?.symbols.flatMap((s) => (s.kind === 'note' ? [s.index] : [])) ?? []
const has = (group: Group, kind: string) => group.symbols.some((s) => s.kind === kind)

/**
 * Onde a quebra de linha entra ao clicar em `x`. Uma frase termina com a divisão: clicar na
 * barra, na nota anterior ou na seguinte põe a quebra depois dela. Longe das barras, vale a
 * preferência. O Rust repete a regra das barras em `next_music`.
 */
export function breakSlot(
  systems: System[],
  row: System,
  groups: Group[],
  lines: number,
  x: number,
  y: number,
  shape: 'break' | 'ragged',
  side: BreakSide,
) {
  if (x < row.left || x > row.right) return
  if (y < row.y - 2 * lineGap || y > row.y + (lines + 1) * lineGap) return
  const notes = row.columns.flatMap((col) =>
    col.glyphs.flatMap((g) =>
      g.symbol.kind === 'note' ? [{ x: col.x + g.x * row.stretch, group: col.index }] : [],
    ),
  )
  if (!notes.length) return
  const clicked = notes.reduce((a, b) => (Math.abs(x - b.x) < Math.abs(x - a.x) ? b : a))
  const { group } = clicked
  const musical = groups.flatMap((g, i) => (has(g, 'note') ? [i] : []))
  const previous = musical[musical.indexOf(group) - 1]
  const next = musical[musical.indexOf(group) + 1]
  // Uma barra que abre a própria sílaba não conta: a quebra só cabe entre sílabas.
  const barAfter = (from: number, to?: number) => {
    if (to === undefined) return false
    const symbols = groups[from].symbols
    const last = symbols.map((s) => s.kind).lastIndexOf('note')
    return (
      symbols.some((s, i) => i > last && s.kind === 'division') ||
      groups.slice(from + 1, to).some((g) => has(g, 'division'))
    )
  }
  // No pes, duas notas ocupam a mesma coluna.
  const inside = notes.filter((n) => n.group === group)
  const opens = previous !== undefined && clicked.x === inside[0].x && barAfter(previous, group)
  const closes = clicked.x === inside.at(-1)!.x && barAfter(group, next)
  let left: number | undefined = group
  if (opens && !(closes && x >= clicked.x)) left = previous
  else if (!closes && side === 'before') left = previous

  const slot: Insertion = {
    group: left ?? group,
    anchor: left === undefined ? noteIndexes(groups[group])[0] : noteIndexes(groups[left]).at(-1)!,
    after: left !== undefined,
    position: 'g',
    shape,
    edge: true,
  }
  // A indicação diz "depois da barra". A operação usa só a nota.
  if (left === undefined) return { x: inside[0].x - noteWidth, y: row.y, offset: 0, slot }
  const following = musical[musical.indexOf(left) + 1]
  if (barAfter(left, following)) slot.bar = 0
  let cut = left + 1
  while (
    cut < groups.length &&
    !has(groups[cut], 'note') &&
    (!has(groups[cut], 'clef') || has(groups[cut], 'division'))
  )
    cut++
  // A prévia fica entre o último sinal da linha e a música que passa à linha seguinte.
  const at = systems.filter((s) => s.columns.some((c) => c.index < cut)).at(-1) ?? row
  const marks = (test: (index: number) => boolean) =>
    at.columns
      .filter((c) => test(c.index))
      .flatMap((c) => c.glyphs.map((g) => c.x + g.x * at.stretch))
  const end = Math.max(at.left, ...marks((index) => index < cut))
  const start = Math.min(...marks((index) => index >= cut))
  const middle = Number.isFinite(start) ? (end + start) / 2 : Math.min(at.right, end + noteWidth)
  return { x: middle, y: at.y, offset: 0, slot }
}
