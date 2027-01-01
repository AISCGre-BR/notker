import { onBeforeUnmount, shallowRef, watch, type Ref } from 'vue'
import { scrollSheet } from './viewTools'
import { frames, withoutAttached, type Box, type Frame } from './selection'
import { IntervalIndex } from './spatial'

/** Arrastar desenha um retângulo e seleciona tudo o que ele tocar. Sem arrasto, é um clique. */
export function useMarquee(
  svg: Ref<SVGSVGElement | undefined>,
  sheet: Ref<unknown>,
  select: (keys: string[], start: PointerEvent) => void,
  click: (start: PointerEvent) => void,
) {
  const area = shallowRef<Box>()
  const touched = shallowRef<string[]>()
  let start: PointerEvent | undefined
  let origin: { x: number; y: number } | undefined
  let latest: PointerEvent | undefined
  let elements: IntervalIndex<Frame> | undefined
  let frame = 0

  function locate(event: PointerEvent) {
    const matrix = svg.value?.getScreenCTM()
    if (matrix) return new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
  }
  function cancel() {
    const active = start
    start = latest = origin = area.value = touched.value = undefined
    elements = undefined
    if (frame) cancelAnimationFrame(frame)
    frame = 0
    window.removeEventListener('blur', cancel)
    window.removeEventListener('keydown', escape, true)
    if (active && svg.value?.hasPointerCapture(active.pointerId))
      svg.value.releasePointerCapture(active.pointerId)
  }
  function escape(event: KeyboardEvent) {
    if (event.key !== 'Escape') return
    // Cancela só o retângulo. A seleção anterior continua.
    event.stopPropagation()
    cancel()
  }
  function down(event: PointerEvent) {
    if (!svg.value || start) return
    origin = locate(event)
    if (!origin) return
    start = event
    svg.value.setPointerCapture(event.pointerId)
    window.addEventListener('blur', cancel)
    window.addEventListener('keydown', escape, true)
  }
  function draw(event: PointerEvent) {
    const point = locate(event)
    if (!point || !origin) return
    const box = {
      left: Math.min(origin.x, point.x),
      right: Math.max(origin.x, point.x),
      top: Math.min(origin.y, point.y),
      bottom: Math.max(origin.y, point.y),
    }
    const previous = area.value
    if (previous && previous.left === box.left && previous.right === box.right &&
      previous.top === box.top && previous.bottom === box.bottom) return
    area.value = box
    const keys = (elements?.query(box.top, box.bottom) ?? [])
      .filter(
        ({ box: b }) =>
          b.left <= box.right && b.right >= box.left && b.top <= box.bottom && b.bottom >= box.top,
      )
      .map(({ key }) => key)
    const next = withoutAttached([...new Set(keys)])
    const before = touched.value
    if (!before || before.length !== next.length || !next.every((key, i) => key === before[i]))
      touched.value = next
  }
  function scroll() {
    frame = 0
    const host = svg.value?.closest<HTMLElement>('.workspace, .paper')
    if (!host || !latest || !area.value) return
    const box = host.getBoundingClientRect()
    const speed = (v: number, min: number, max: number) =>
      Math.min(24, Math.max(-24, Math.min(0, v - min - 32) + Math.max(0, v - max + 32))) / 2
    const dx = speed(latest.clientX, box.left, box.right)
    const dy = speed(latest.clientY, box.top, box.bottom)
    if (!dx && !dy) return
    scrollSheet(host, dx, dy)
    draw(latest)
    frame = requestAnimationFrame(scroll)
  }
  function move(event: PointerEvent) {
    if (!start || start.pointerId !== event.pointerId) return false
    if (!area.value) {
      if (Math.hypot(event.clientX - start.clientX, event.clientY - start.clientY) <= 3) return true
      if (svg.value) elements = new IntervalIndex(frames(svg.value), ({ box }) => [box.top, box.bottom])
    }
    latest = event
    draw(event)
    if (!frame) frame = requestAnimationFrame(scroll)
    return true
  }
  function up(event: PointerEvent) {
    if (!start || start.pointerId !== event.pointerId) return false
    move(event)
    const first = start
    const keys = touched.value
    cancel()
    if (keys) select(keys, first)
    else click(first)
    return true
  }
  watch(sheet, cancel)
  onBeforeUnmount(cancel)
  return { area, touched, down, move, up, cancel }
}
