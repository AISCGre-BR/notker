// Mão e zoom: gestos que só mudam a vista, na partitura, na janela da sílaba e na referência.
import { nextTick, onBeforeUnmount, onMounted } from 'vue'
import { listen } from '@tauri-apps/api/event'

export type ViewTool = 'hand' | 'zoom'
type Point = { x: number; y: number }
/** O que muda de tamanho dentro da área rolável: a folha ou as páginas da referência. */
const paper = '.sheet-frame, .sheet, .modern-pages, .reference-pages'

/**
 * Rola em pixels inteiros. Com frações, o WebKitGTK desenha a folha acima de onde recebe os
 * cliques, e o desvio se soma a cada passo do zoom.
 */
export function scrollSheet(el: HTMLElement, dx: number, dy: number) {
  el.scrollTo(Math.round(el.scrollLeft + dx), Math.round(el.scrollTop + dy))
}

// Na WebKitGTK, registrar ou remover um ouvinte de ponteiro com a folha na tela
// obriga a recalcular as regiões de evento dela inteira (cerca de 100 ms). Os
// ouvintes da Mão e da lupa ficam fixos; o arrasto só diz quem os atende. Trocar o cursor
// para a mão fechada custava o mesmo, porque ele é herdado.
type Drag = { move: (p: PointerEvent) => void; end: (p: PointerEvent) => void }
const drags = new WeakMap<HTMLElement, Drag>()
const prepared = new WeakSet<HTMLElement>()
export function preparePan(el: HTMLElement) {
  if (prepared.has(el)) return
  prepared.add(el)
  el.addEventListener('pointermove', (p) => drags.get(el)?.move(p))
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture'] as const)
    el.addEventListener(type, (p) => drags.get(el)?.end(p))
}

/** Arrasta a folha dentro da área rolável. */
export function pan(event: PointerEvent, el: HTMLElement) {
  const x = el.scrollLeft + event.clientX
  const y = el.scrollTop + event.clientY
  let latest: Point | undefined
  let frame: number | undefined
  const pointer = event.pointerId
  function draw() {
    frame = undefined
    const point = latest
    latest = undefined
    if (point) el.scrollTo(Math.round(x - point.x), Math.round(y - point.y))
  }
  function move(p: PointerEvent) {
    if (p.pointerId !== pointer) return
    latest = { x: p.clientX, y: p.clientY }
    if (frame === undefined) frame = requestAnimationFrame(draw)
  }
  function end(p: PointerEvent) {
    if (p.pointerId !== pointer) return
    // O último deslocamento não deve se perder ao soltar antes do quadro.
    if (p.type === 'pointerup') latest = { x: p.clientX, y: p.clientY }
    if (frame !== undefined) cancelAnimationFrame(frame)
    draw()
    drags.delete(el)
  }
  el.setPointerCapture(pointer)
  preparePan(el)
  drags.set(el, { move, end })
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

// Suavização em log(zoom): a proporção, não os pontos percentuais,
// determina a sensação de movimento. O passo só depende do tempo real.
export function smoothZoom(shown: number, target: number, elapsedMs: number) {
  const remaining = Math.log(target / shown) * Math.exp(-Math.max(0, elapsedMs) / 24)
  // Termine sem cauda infinita: menos de 0,05% da escala visual.
  return Math.abs(remaining) <= 0.0005 ? target : target * Math.exp(-remaining)
}

type Surface = {
  el?: HTMLElement
  limits: readonly [number, number]
  zoom: () => number
  set: (value: number) => void
  // Na vista não editável, dimensione a moldura sem redimensionar o SVG.
  direct?: (value: number) => { zoom: number; width: number }
}
type Gesture = {
  surface: Surface
  el: HTMLElement
  page: Element
  from: number
  target: number
  filtered: number
  applied: number
  lastFrame?: number
  released: boolean
  height: number
  rx: number
  ry: number
  at: Point
  source: 'wheel' | 'pinch'
}
const directOwner = new WeakMap<Element, Gesture>()
/**
 * Pinça e Ctrl + rolagem ampliam somente a superfície sob o ponteiro.
 * Em modo Mão/Zoom, não faça toda a árvore Vue reagir a cada quadro.
 */
export function useTrackpad(surface: () => Surface) {
  let gesture: Gesture | undefined
  let frame: number | undefined
  let ending: ReturnType<typeof setTimeout>
  let disposed = false

  function current(active: Gesture) {
    return !disposed && surface().el === active.el && active.el.contains(active.page)
  }
  function anchor(active: Gesture) {
    const box = active.page.getBoundingClientRect()
    scrollSheet(active.el, box.left + active.rx * box.width - active.at.x,
      box.top + active.ry * box.height - active.at.y)
    active.el.dispatchEvent(new Event('notker-viewport-change'))
  }
  function drawDirect(active: Gesture, zoom: number) {
    if (!current(active) || zoom === active.applied) return
    const next = active.surface.direct!(zoom)
    if (next.zoom === active.applied) return
    active.applied = next.zoom
    const frame = active.page as HTMLElement
    if (directOwner.get(active.page) !== active) {
      directOwner.set(active.page, active)
      frame.setAttribute('data-gesture', '')
    }
    const factor = next.zoom / active.from
    frame.style.setProperty('--notker-gesture-width', next.width + 'px')
    frame.style.setProperty('--notker-gesture-height', active.height * factor + 'px')
    frame.style.setProperty('--notker-gesture-scale', String(factor))
    anchor(active)
  }
  async function drawNormal(active: Gesture, zoom: number, final = false) {
    if (!current(active) || zoom === active.applied) return
    active.surface.set(zoom)
    const applied = active.surface.zoom()
    if (applied === active.applied) return
    active.applied = applied
    await nextTick()
    // Não recentre uma revisão de zoom que já perdeu a validade.
    if ((gesture === active || (final && !gesture)) && current(active)
      && active.applied === applied && active.surface.zoom() === applied) anchor(active)
  }
  function schedule(active: Gesture) {
    if (frame !== undefined) return
    active.lastFrame ??= performance.now()
    frame = requestAnimationFrame(time => draw(active, time))
  }
  function draw(active: Gesture, time: number) {
    if (gesture !== active) return
    frame = undefined
    if (!current(active)) return finish(false)
    const elapsed = time - (active.lastFrame ?? time)
    active.lastFrame = time
    // O filtro é contínuo; a superfície pode arredondar o zoom exibido
    // (0,1 ponto percentual), mas não deve interromper a convergência.
    active.filtered = smoothZoom(active.filtered, active.target, elapsed)
    const settled = active.filtered === active.target
    if (settled && active.released) return finish()
    if (active.surface.direct) drawDirect(active, active.filtered)
    else void drawNormal(active, active.filtered)
    if (!settled) schedule(active)
    else active.lastFrame = undefined
  }
  // O fim natural da pinça (ou a pausa da roda) deixa convergir a escala.
  // Uma mudança de ferramenta, clique ou superfície exige conclusão já.
  function release() {
    clearTimeout(ending)
    const active = gesture
    if (!active) return
    active.released = true
    if (active.filtered === active.target) finish()
    else schedule(active)
  }
  function finish(commit = true) {
    clearTimeout(ending)
    const active = gesture
    if (frame !== undefined) cancelAnimationFrame(frame)
    frame = undefined
    gesture = undefined
    if (!active) return
    if (!active.surface.direct) {
      if (commit) void drawNormal(active, active.target, true)
      return
    }
    if (commit && current(active)) {
      drawDirect(active, active.target)
      active.surface.set(active.applied)
    }
    // O valor reativo assume o mesmo tamanho antes de retirar a variável.
    // Uma pinça nova pode começar antes desse nextTick.
    void nextTick(() => {
      if (directOwner.get(active.page) === active) {
        directOwner.delete(active.page)
        const style = (active.page as HTMLElement).style
        for (const key of ['width', 'height', 'scale'])
          style.removeProperty('--notker-gesture-' + key)
        active.page.removeAttribute('data-gesture')
        active.el.dispatchEvent(new Event('notker-viewport-change'))
      }
    })
  }
  function begin(at: Point, source: Gesture['source']) {
    finish()
    const target = surface()
    const el = target.el
    const page = el?.querySelector(paper)
    if (!el || !page || !el.contains(document.elementFromPoint(at.x, at.y))) return
    const box = page.getBoundingClientRect()
    if (!(box.width > 0 && box.height > 0)) return
    const zoom = target.zoom()
    gesture = {
      surface: target, el, page, at, source, from: zoom,
      target: zoom, filtered: zoom, applied: zoom, released: false, height: box.height,
      rx: (at.x - box.left) / box.width,
      ry: (at.y - box.top) / box.height,
    }
  }
  function change(zoom: number) {
    const active = gesture
    if (!active || !Number.isFinite(zoom) || zoom <= 0) return
    const [min, max] = active.surface.limits
    // Acumule a entrada (não o zoom atrasado pelo filtro) e descarte
    // o excesso no limite para poder imediatamente inverter o sentido.
    active.target = Math.max(min, Math.min(max, zoom))
    active.released = false
    if (active.filtered !== active.target) schedule(active)
  }
  function wheel(event: WheelEvent) {
    if (!event.ctrlKey) {
      if (gesture?.source === 'wheel') finish()
      return
    }
    event.preventDefault()
    const at = { x: event.clientX, y: event.clientY }
    if (!gesture || gesture.source !== 'wheel' || !current(gesture)) begin(at, 'wheel')
    else if (Math.hypot(gesture.at.x - at.x, gesture.at.y - at.y) > 2) {
      // O centro da pinça pode se mover. Reancore no tamanho visível,
      // conservando a escala acumulada e sem confirmar um zoom por evento.
      if (!gesture.el.contains(document.elementFromPoint(at.x, at.y))) finish()
      else {
        const box = gesture.page.getBoundingClientRect()
        if (!(box.width > 0 && box.height > 0)) finish()
        else {
          gesture.at = at
          gesture.rx = (at.x - box.left) / box.width
          gesture.ry = (at.y - box.top) / box.height
        }
      }
    }
    if (!gesture) return
    const delta = (event.deltaMode ? 16 : 1) * event.deltaY
    const step = Math.max(-0.15, Math.min(0.15, -delta / 150))
    change(gesture.target * Math.exp(step))
    clearTimeout(ending)
    ending = setTimeout(release, 180)
  }
  function settle() { finish() }
  onMounted(() => {
    window.addEventListener('wheel', wheel, { passive: false })
    window.addEventListener('pointerdown', settle, true)
    window.addEventListener('blur', settle)
  })
  const stop = listen<{ scale: number | null; end?: boolean } & Point>('pinch', ({ payload }) => {
    const { scale, x, y, end } = payload
    if (end) {
      if (gesture?.source === 'pinch') release()
    } else if (scale === null) begin({ x, y }, 'pinch')
    else if (gesture?.source === 'pinch' && !gesture.released) change(gesture.from * scale)
  }).catch(() => undefined)
  onBeforeUnmount(() => {
    disposed = true
    finish(false)
    window.removeEventListener('wheel', wheel)
    window.removeEventListener('pointerdown', settle, true)
    window.removeEventListener('blur', settle)
    void stop.then((off) => off?.())
  })
  return { finish: settle }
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
    drags.delete(el)
    window.removeEventListener('keydown', escape, true)
  }
  function escape(key: KeyboardEvent) {
    if (key.key !== 'Escape') return
    key.stopPropagation()
    finish()
  }
  function up(p: PointerEvent) {
    finish()
    // Gesto cancelado pelo sistema: não mude o zoom.
    if (p.type !== 'pointerup') return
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
  preparePan(el)
  drags.set(el, { move, end: up })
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
