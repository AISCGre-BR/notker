import { onBeforeUnmount, shallowRef, watch, type Ref } from 'vue'
import type { layout } from './layout'
import { lineGap } from './greciliae'

// Arrasto no espaço livre seleciona em ordem musical, inclusive entre sistemas.
export function useSweep(
  svg: Ref<SVGSVGElement | undefined>,
  sheet: Ref<ReturnType<typeof layout>>,
  select: (first: number, last: number) => void,
) {
  const span = shallowRef<{ first: number; last: number }>()
  let start: PointerEvent | undefined
  let latest: PointerEvent | undefined
  let frame = 0

  function nearest(event: PointerEvent) {
    const matrix = svg.value?.getScreenCTM()
    if (!matrix) return
    const p = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
    let best = Infinity,
      index: number | undefined
    let rowDistance = Infinity
    for (const row of sheet.value.systems) {
      const distance = Math.abs(row.y + sheet.value.bottom / 2 - p.y)
      if (distance > rowDistance) continue
      for (const col of row.columns)
        for (const g of col.glyphs) {
          if (g.symbol.kind !== 'note') continue
          const d =
            Math.abs(col.x + g.x * row.stretch - p.x) +
            Math.min(lineGap, Math.abs(row.y + g.y - p.y)) * 0.15
          if (distance < rowDistance || d < best) {
            best = d
            index = g.symbol.index
            rowDistance = distance
          }
        }
    }
    return index
  }
  function cancel() {
    const active = start
    start = latest = undefined
    span.value = undefined
    if (frame) cancelAnimationFrame(frame)
    frame = 0
    window.removeEventListener('blur', cancel)
    window.removeEventListener('keydown', escape, true)
    if (active && svg.value?.hasPointerCapture(active.pointerId))
      svg.value.releasePointerCapture(active.pointerId)
  }
  function escape(event: KeyboardEvent) {
    if (event.key === 'Escape') cancel()
  }
  function down(event: PointerEvent, initial?: number) {
    if (!svg.value || event.button !== 0 || !event.isPrimary || start) return
    const first = initial ?? nearest(event)
    if (first === undefined) return
    start = event
    svg.value.setPointerCapture(event.pointerId)
    span.value = { first, last: nearest(event) ?? first }
    window.addEventListener('blur', cancel)
    window.addEventListener('keydown', escape, true)
  }
  function scroll() {
    frame = 0
    const host = svg.value?.closest('.workspace')
    if (!host || !latest || !span.value) return
    const box = host.getBoundingClientRect()
    const speed = (v: number, min: number, max: number) =>
      Math.min(24, Math.max(-24, Math.min(0, v - min - 32) + Math.max(0, v - max + 32))) / 2
    const dx = speed(latest.clientX, box.left, box.right)
    const dy = speed(latest.clientY, box.top, box.bottom)
    if (!dx && !dy) return
    host.scrollBy(dx, dy)
    const last = nearest(latest)
    if (last !== undefined && last !== span.value.last)
      span.value = { first: span.value.first, last }
    frame = requestAnimationFrame(scroll)
  }
  function move(event: PointerEvent) {
    if (!start || !span.value || start.pointerId !== event.pointerId) return false
    latest = event
    const last = nearest(event)
    if (last !== undefined && span.value.last !== last)
      span.value = { first: span.value.first, last }
    if (!frame) frame = requestAnimationFrame(scroll)
    return true
  }
  function up(event: PointerEvent) {
    if (!start || start.pointerId !== event.pointerId || !span.value) return
    const { first } = span.value
    const last = nearest(event) ?? span.value.last
    const changed =
      start.shiftKey || Math.hypot(event.clientX - start.clientX, event.clientY - start.clientY) > 3
    cancel()
    if (changed) select(first, last)
  }
  watch(sheet, cancel)
  onBeforeUnmount(cancel)
  return { span, down, move, up, cancel }
}
