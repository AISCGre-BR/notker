// Mão e zoom: gestos que só mudam a vista, na partitura, na janela da sílaba e na referência.
import { nextTick, onBeforeUnmount, onMounted } from 'vue'
import { listen } from '@tauri-apps/api/event'

export type ViewTool = 'hand' | 'zoom'
type Point = { x: number; y: number }
/** O que muda de tamanho dentro da área rolável: a folha ou as páginas da referência. */
const paper = '.sheet, .modern-pages, .reference-pages'

/**
 * Rola em pixels inteiros. Com frações, o WebKitGTK desenha a folha acima de onde recebe os
 * cliques, e o desvio se soma a cada passo do zoom.
 */
export function scrollSheet(el: HTMLElement, dx: number, dy: number) {
  el.scrollTo(Math.round(el.scrollLeft + dx), Math.round(el.scrollTop + dy))
}

/** Arrasta a folha dentro da área rolável. */
function pan(event: PointerEvent, el: HTMLElement) {
  const x = el.scrollLeft + event.clientX
  const y = el.scrollTop + event.clientY
  const move = (p: PointerEvent) =>
    scrollSheet(el, x - p.clientX - el.scrollLeft, y - p.clientY - el.scrollTop)
  function end() {
    el.style.cursor = ''
    el.removeEventListener('pointermove', move)
    el.removeEventListener('lostpointercapture', end)
  }
  el.style.cursor = 'grabbing'
  el.setPointerCapture(event.pointerId)
  el.addEventListener('pointermove', move)
  el.addEventListener('lostpointercapture', end)
}

/** Muda o zoom e leva o ponto `from` da folha para o ponto `to` da janela. */
export async function zoomAround(el: HTMLElement, change: () => void, from: Point, to = from) {
  const page = el.querySelector(paper)
  if (!page) return change()
  const box = page.getBoundingClientRect()
  const rx = (from.x - box.left) / box.width
  const ry = (from.y - box.top) / box.height
  change()
  await nextTick()
  const next = page.getBoundingClientRect()
  scrollSheet(el, next.left + rx * next.width - to.x, next.top + ry * next.height - to.y)
}

/** Amplia a partir do centro do que está à vista. */
export function zoomCentre(el: HTMLElement | undefined, change: () => void) {
  if (!el) return change()
  const box = el.getBoundingClientRect()
  void zoomAround(el, change, {
    x: box.left + el.clientWidth / 2,
    y: box.top + el.clientHeight / 2,
  })
}

type Surface = { el?: HTMLElement; zoom: () => number; set: (value: number) => void }
/**
 * Pinça e Ctrl + rolagem ampliam a partitura, ou a referência, sob o ponteiro, sem mexer no resto da janela. No
 * Windows, a pinça chega como Ctrl + rolagem.
 */
export function useTrackpad(surface: () => Surface) {
  let gesture:
    | {
        el: HTMLElement
        page: Element
        from: number
        zoom: number
        rx: number
        ry: number
        at: Point
      }
    | undefined
  let frame = 0
  let ending: ReturnType<typeof setTimeout>

  function begin(at: Point) {
    finish()
    const { el, zoom } = surface()
    const page = el?.querySelector(paper)
    if (!el || !page || !el.contains(document.elementFromPoint(at.x, at.y))) return
    const box = page.getBoundingClientRect()
    gesture = {
      el,
      page,
      at,
      from: zoom(),
      zoom: zoom(),
      rx: (at.x - box.left) / box.width,
      ry: (at.y - box.top) / box.height,
    }
  }
  function finish() {
    clearTimeout(ending)
    if (frame) cancelAnimationFrame(frame)
    frame = 0
    gesture = undefined
  }
  // Vários eventos podem chegar antes de um quadro. O ponto da folha é sempre o do começo do
  // gesto, para que os arredondamentos da rolagem não se somem.
  async function draw() {
    frame = 0
    if (!gesture) return
    const { el, page, zoom, rx, ry, at } = gesture
    surface().set(zoom)
    // Quem guarda o zoom impõe os limites.
    gesture.zoom = surface().zoom()
    await nextTick()
    const box = page.getBoundingClientRect()
    scrollSheet(el, box.left + rx * box.width - at.x, box.top + ry * box.height - at.y)
  }
  function change(zoom: number) {
    if (!gesture) return
    gesture.zoom = zoom
    if (!frame) frame = requestAnimationFrame(draw)
  }
  function wheel(event: WheelEvent) {
    if (!event.ctrlKey) return
    event.preventDefault()
    const at = { x: event.clientX, y: event.clientY }
    if (!gesture || Math.hypot(gesture.at.x - at.x, gesture.at.y - at.y) > 2) begin(at)
    if (!gesture) return
    // Uma volta da roda do mouse vale no máximo 15%. O trackpad manda passos bem menores.
    const delta = (event.deltaMode ? 16 : 1) * event.deltaY
    const step = Math.max(-0.15, Math.min(0.15, -delta / 150))
    change(gesture.zoom * Math.exp(step))
    clearTimeout(ending)
    ending = setTimeout(() => (gesture = undefined), 300)
  }
  onMounted(() => window.addEventListener('wheel', wheel, { passive: false }))
  const stop = listen<{ scale: number | null } & Point>('pinch', ({ payload }) => {
    const { scale, x, y } = payload
    if (scale === null) begin({ x, y })
    else if (gesture) change(gesture.from * scale)
  }).catch(() => undefined)
  onBeforeUnmount(() => {
    finish()
    window.removeEventListener('wheel', wheel)
    void stop.then((off) => off?.())
  })
}

/** Um clique aproxima; Shift, Alt ou o botão direito afastam. Um arrasto enche a janela com a área. */
function magnifier(
  event: PointerEvent,
  el: HTMLElement,
  zoom: number,
  set: (value: number) => void,
) {
  const start = { x: event.clientX, y: event.clientY }
  const away = event.button === 2 || event.shiftKey || event.altKey
  const frame = document.createElement('div')
  frame.className = 'zoom-frame'
  document.body.append(frame)
  const area = (p: PointerEvent) => ({
    left: Math.min(start.x, p.clientX),
    top: Math.min(start.y, p.clientY),
    width: Math.abs(p.clientX - start.x),
    height: Math.abs(p.clientY - start.y),
  })
  function move(p: PointerEvent) {
    if (away) return
    for (const [side, value] of Object.entries(area(p))) frame.style.setProperty(side, value + 'px')
  }
  function finish() {
    frame.remove()
    el.removeEventListener('pointermove', move)
    el.removeEventListener('pointerup', up)
    el.removeEventListener('lostpointercapture', finish)
    window.removeEventListener('keydown', escape, true)
  }
  function escape(key: KeyboardEvent) {
    if (key.key !== 'Escape') return
    key.stopPropagation()
    finish()
  }
  function up(p: PointerEvent) {
    finish()
    const { left, top, width, height } = area(p)
    if (away || width < 8 || height < 8)
      return void zoomAround(el, () => set(away ? zoom / 1.5 : zoom * 1.5), start)
    const view = el.getBoundingClientRect()
    const factor = Math.min(el.clientWidth / width, el.clientHeight / height)
    void zoomAround(
      el,
      () => set(zoom * factor),
      { x: left + width / 2, y: top + height / 2 },
      { x: view.left + el.clientWidth / 2, y: view.top + el.clientHeight / 2 },
    )
  }
  el.setPointerCapture(event.pointerId)
  el.addEventListener('pointermove', move)
  el.addEventListener('pointerup', up)
  el.addEventListener('lostpointercapture', finish)
  window.addEventListener('keydown', escape, true)
}

/** O botão central arrasta a folha com qualquer ferramenta. */
export function viewGesture(
  event: PointerEvent,
  el: HTMLElement | undefined,
  tool: ViewTool | undefined,
  zoom: number,
  set: (value: number) => void,
) {
  if (!el || !event.isPrimary) return
  const box = el.getBoundingClientRect()
  // As barras de rolagem ficam fora da área de conteúdo.
  if (event.clientX > box.left + el.clientWidth || event.clientY > box.top + el.clientHeight) return
  const hand = event.button === 1 || (tool === 'hand' && event.button === 0)
  if (!hand && (tool !== 'zoom' || ![0, 2].includes(event.button))) return
  event.preventDefault()
  if (hand) pan(event, el)
  else magnifier(event, el, zoom, set)
}
