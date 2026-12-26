import { onBeforeUnmount, shallowRef, watch, type Ref } from 'vue'
import { nabcStep } from './nabc'
import { moveUnit } from './nabcEdit'
import type { Transcription } from './layout'
import type { Operation } from './model'

type Gesture = {
  owner: SVGGElement
  pointer: number
  group: number
  item: Transcription
  unit: number
  x: number
  y: number
  stepX: number
  stepY: number
}

export function useNabcDrag(enabled: Ref<boolean>, commit: (op: Operation) => void) {
  let active: Gesture | undefined
  let clicked: number | undefined
  let suppress = false
  const preview = shallowRef<{
    item: Transcription
    unit: number
    transform: string
    value?: string
  }>()

  function unitAt(event: MouseEvent) {
    const raw = (event.target as Element | undefined)?.getAttribute?.('data-unit')
    return raw == null ? undefined : Number(raw)
  }
  function down(event: PointerEvent, group: number, item: Transcription) {
    if (active) {
      cancel()
      if (event.button !== 0) return
    }
    suppress = false
    clicked = unitAt(event)
    // A caixa de texto pode ser bem menor que a área visível do campo.
    // Se o clique cair entre glifos, use o contorno mais próximo.
    if (clicked === undefined && item.run.bounds.length) {
      const matrix = (event.currentTarget as SVGGElement).getScreenCTM()
      if (matrix) {
        const { x } = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
        let best = Infinity
        for (const [index, box] of item.run.bounds.entries()) {
          const distance = Math.max(0, box.left - x, x - box.right)
          if (distance < best) {
            best = distance
            clicked = index
          }
        }
      }
    }
    if (!enabled.value || event.button !== 0 || !event.isPrimary || clicked === undefined) return
    if (item.run.signs.some((s) => s.unit === clicked && s.missing)) return
    const owner = event.currentTarget as SVGGElement
    const matrix = owner.getScreenCTM()
    if (!matrix || !matrix.a || !matrix.d) return
    const step = nabcStep(item.font, item.size)
    owner.setPointerCapture(event.pointerId)
    active = {
      owner,
      pointer: event.pointerId,
      group,
      item,
      unit: clicked,
      x: event.clientX,
      y: event.clientY,
      stepX: step.x * matrix.a,
      stepY: step.y * matrix.d,
    }
    window.addEventListener('keydown', cancel, true)
  }
  function move(event: PointerEvent) {
    if (!active || active.pointer !== event.pointerId) return false
    if (event.buttons & 2) {
      cancel()
      return true
    }
    const { x, y, stepX, stepY, item, unit } = active
    const dx = event.clientX - x,
      dy = y - event.clientY
    if (!preview.value && Math.hypot(dx, dy) < 3) return true
    const horizontal = Math.max(-16, Math.min(16, Math.round(dx / stepX)))
    const vertical = Math.round(dy / stepY)
    const step = nabcStep(item.font, item.size)
    const value = moveUnit(item.source, item.run.units[unit], horizontal, vertical)
    preview.value = {
      item,
      unit,
      value,
      transform: 'translate(' + horizontal * step.x + ' ' + -vertical * step.y + ')',
    }
    return true
  }
  function cancel() {
    if (!active) return
    suppress = true
    const { owner, pointer } = active
    active = undefined
    preview.value = undefined
    window.removeEventListener('keydown', cancel, true)
    if (owner.hasPointerCapture(pointer)) owner.releasePointerCapture(pointer)
  }
  function up(event: PointerEvent) {
    if (!active || event.pointerId !== active.pointer) return false
    const { group, item } = active
    move(event)
    if (!active) return true
    const result = preview.value
    cancel()
    suppress = !!result || event.button !== 0
    if (event.button === 0 && result?.value && result.value !== item.source) {
      commit({
        type: 'nabc',
        group,
        updates: [{ segment: item.segment, layer: item.layer, value: result.value }],
      })
    }
    return true
  }
  function click(event: MouseEvent) {
    if (suppress && event.type !== 'contextmenu') {
      suppress = false
      return
    }
    return { unit: unitAt(event) ?? clicked }
  }
  function lost(event: PointerEvent) {
    if (active?.pointer === event.pointerId) cancel()
  }
  watch(enabled, cancel)
  onBeforeUnmount(cancel)
  return { preview, down, move, up, lost, cancel, click }
}
