import { computed, onBeforeUnmount, shallowRef, watch, type Ref } from 'vue'
import { lineGap, noteWidth } from './greciliae'
import { pitchNames, plainText, staffIndex, type Group, type Note, type Score } from './model'
import type { layout } from './layout'
import { IntervalIndex } from './spatial'

type Sheet = ReturnType<typeof layout>
type Target = { group: number; note: Note }
type Row = Sheet['systems'][number]
const rows = new WeakMap<Sheet, IntervalIndex<Row>>()
function nearRows(sheet: Sheet, y: number, margin: number) {
  let index = rows.get(sheet)
  if (!index) {
    index = new IntervalIndex(sheet.systems, row => [row.y - 2 * lineGap, row.y + sheet.bottom + 2 * lineGap])
    rows.set(sheet, index)
  }
  // A conferência abaixo usa a expressão original, inclusive nos limites.
  const epsilon = Math.max(1, Math.abs(y), Math.abs(margin)) * Number.EPSILON * 8
  return index.query(y - margin - epsilon, y + margin + epsilon)
}
export type PreviewStep = (group: number, index: number, delta: number) => Promise<Group>

// A margem mínima é em pixels de tela. No pes, as áreas de duas notas
// podem coincidir, então compare as distâncias aos centros já justificados.
export function nearestNote(sheet: Sheet, x: number, y: number, scale: number) {
  let best: Target | undefined
  let distance = Infinity
  const margin = 5 / scale
  for (const row of nearRows(sheet, y, margin)) {
    if (y < row.y - 2 * lineGap - margin || y > row.y + sheet.bottom + 2 * lineGap + margin)
      continue
    for (const col of row.columns) {
      for (const g of col.glyphs) {
        if (g.symbol.kind !== 'note') continue
        const dx = x - col.x - g.x * row.stretch
        const dy = y - row.y - g.y
        if (
          Math.abs(dx) > Math.max(margin, (noteWidth * row.stretch) / 2) ||
          Math.abs(dy) > Math.max(margin, lineGap / (g.stacked ? 4 : 2))
        )
          continue
        const d = dx * dx + dy * dy
        if (d < distance) {
          best = { group: col.index, note: g.symbol }
          distance = d
        }
      }
    }
  }
  return best
}

type Gesture = Target & {
  pointer: number
  startY: number
  stepPixels: number
  cache: Map<number, Promise<Group>>
}

export function dragDelta(dy: number, stepPixels: number) {
  // Diminua a tolerância em zoom baixo para não pular o primeiro grau.
  if (Math.abs(dy) < Math.min(3, stepPixels)) return 0
  return Math.sign(dy) * Math.round(Math.abs(dy) / stepPixels)
}

export function useNoteDrag(
  svg: Ref<SVGSVGElement | undefined>,
  sheet: Ref<Sheet>,
  props: { score: Score; zoom: number; previewStep?: PreviewStep },
  enabled: Ref<boolean>,
  commit: (index: number, delta: number) => void,
  onError: (message: string) => void,
) {
  const target = shallowRef<Target>()
  const gesture = shallowRef<Gesture>()
  const delta = shallowRef(0)
  const projection = shallowRef<Group>()
  const invalid = computed(() => {
    if (!gesture.value) return false
    const position = staffIndex(gesture.value.note.position) + delta.value
    return position < 0 || position > 2 * props.score.lines + 4
  })

  function locate(event: PointerEvent) {
    if (!enabled.value || (event.target as Element).closest('foreignObject, .syllable')) return
    const matrix = svg.value?.getScreenCTM()
    if (!matrix) return
    const point = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
    return nearestNote(sheet.value, point.x, point.y, matrix.d)
  }

  function down(event: PointerEvent) {
    if (gesture.value && event.button === 2) return cancel()
    if (gesture.value || event.button !== 0 || !event.isPrimary) return
    const hit = locate(event)
    const canvas = svg.value
    const matrix = canvas?.getScreenCTM()
    if (!hit || !canvas || !matrix) return
    canvas.setPointerCapture(event.pointerId)
    target.value = hit
    gesture.value = {
      ...hit,
      pointer: event.pointerId,
      startY: event.clientY,
      stepPixels: (matrix.d * lineGap) / 2,
      cache: new Map(),
    }
    window.addEventListener('keydown', key, true)
  }

  function move(event: PointerEvent) {
    const active = gesture.value
    if (!active) {
      const hit = locate(event)
      if (hit?.note !== target.value?.note) target.value = hit
      return
    }
    if (event.pointerId !== active.pointer) return
    if (event.buttons & 2) return cancel()
    delta.value = dragDelta(active.startY - event.clientY, active.stepPixels)
  }

  // Uma prévia pesada por vez. Ao mover rapidamente, apenas a última altura
  // ainda desejada entra na fila; alturas intermediárias não ocupam o Rust.
  let inFlight: Promise<Group> | undefined
  // Ignore respostas tardias, inclusive após Esc ou troca de documento.
  watch(delta, async (steps, _, cleanup) => {
    projection.value = undefined
    const active = gesture.value
    const preview = props.previewStep
    if (!active || !steps || invalid.value || !preview) return
    let stale = false
    cleanup(() => {
      stale = true
    })
    try {
      let pending = active.cache.get(steps)
      while (!pending && inFlight) {
        await inFlight.catch(() => {})
        if (stale || gesture.value !== active) return
        pending = active.cache.get(steps)
      }
      if (!pending) {
        pending = preview(active.group, active.note.index, steps)
        active.cache.set(steps, pending)
        inFlight = pending
        const release = () => {
          if (inFlight === pending) inFlight = undefined
        }
        void pending.then(release, release)
      }
      const group = await pending
      if (!stale && gesture.value === active) projection.value = group
    } catch (error) {
      if (!stale && gesture.value === active) {
        cancel()
        onError('Arrasto cancelado. ' + String(error))
      }
    }
  })

  function up(event: PointerEvent) {
    const active = gesture.value
    if (!active || active.pointer !== event.pointerId) return
    move(event)
    const steps = delta.value
    const valid = gesture.value && !invalid.value && event.button === 0
    cancel()
    if (valid) commit(active.note.index, steps)
  }

  function key(event: KeyboardEvent) {
    if (!['Control', 'Alt', 'Shift', 'Meta'].includes(event.key)) cancel()
  }
  function leave() {
    if (!gesture.value) target.value = undefined
  }
  function cancel() {
    const active = gesture.value
    gesture.value = undefined
    target.value = undefined
    delta.value = 0
    projection.value = undefined
    if (!active) return
    window.removeEventListener('keydown', key, true)
    if (svg.value?.hasPointerCapture(active.pointer))
      svg.value.releasePointerCapture(active.pointer)
  }
  function lost(event: PointerEvent) {
    if (gesture.value?.pointer === event.pointerId) cancel()
  }
  watch([sheet, enabled, () => props.zoom], cancel)
  onBeforeUnmount(cancel)

  const description = computed(() => {
    const hit = target.value
    if (!hit) return ''
    if (invalid.value) return 'Fora da pauta · soltar cancela'
    const group = projection.value ?? props.score.groups[hit.group]
    let figure = ''
    for (const symbol of group.symbols) {
      if (symbol.kind !== 'note') continue
      if (symbol.glyph) figure = symbol.glyph.kind
      if (symbol.index === hit.note.index) {
        const lyric = plainText(group.lyric)
        const pitch = pitchNames[symbol.pitch ?? ''] ?? symbol.position
        return [
          pitch,
          figure || symbol.shape,
          lyric && '“' + lyric + '”',
          gesture.value && 'Esc cancela',
        ]
          .filter(Boolean)
          .join(' · ')
      }
    }
    return ''
  })
  const moving = () => delta.value !== 0
  return { moving, target, gesture, invalid, projection, description, down, move, up, leave, cancel, lost }
}
