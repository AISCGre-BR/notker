// A folha mantém as coordenadas integrais; apenas a vista de navegação
// deixa de materializar sistemas distantes do viewport.
import { computed, onBeforeUnmount, shallowRef, watch, type Ref } from 'vue'
import { lineGap } from './greciliae'
import type { SheetLayout } from './layout'

type Window = { first: number; end: number }
/** Pautas já montadas que se conservam além da margem, para ir e voltar. */
const spare = 4
type Band = { top: number; bottom: number }
type Row = SheetLayout['systems'][number]

/** Inclua o desenho e uma margem para sinais que ultrapassam a pauta. */
export function rowWindow(rows: readonly Row[], view: Band, previous?: Window): Window {
  const span = view.bottom - view.top
  const bounds = (pad: number): Window => {
    let first = rows.length, end = 0
    for (const [i, row] of rows.entries()) {
      const top = row.y - row.ascent - 2 * lineGap
      const bottom = row.y + row.lyricY + row.below + 2 * lineGap
      if (top <= view.bottom + pad && bottom >= view.top - pad) {
        first = Math.min(first, i)
        end = i + 1
      }
    }
    return first < end ? { first, end } : { first: 0, end: 0 }
  }
  const wanted = bounds(Math.max(span * 0.75, 3 * lineGap))
  // Não remonte pautas ao cruzar cada pixel. Renove a margem quando a
  // vista chega perto do limite, ou quando o zoom torna a janela grande.
  const guard = bounds(Math.max(span * 0.15, lineGap))
  if (previous && previous.first <= guard.first && previous.end >= guard.end
    && previous.end - previous.first <= wanted.end - wanted.first + 2)
    return previous
  return wanted
}

/**
 * Aproxima a janela montada da desejada sem engasgar a rolagem: no máximo uma
 * pauta nova de cada lado por quadro. O que está à vista entra de uma vez.
 * `settled` falso pede mais um quadro.
 */
export function stepWindow(rows: readonly Row[], view: Band, previous?: Window) {
  const target = rowWindow(rows, view, previous)
  const seen = rows.flatMap((row, i) =>
    row.y - row.ascent - 2 * lineGap <= view.bottom && row.y + row.lyricY + row.below + 2 * lineGap >= view.top
      ? [i] : [])
  // Primeira janela ou salto para longe: não há o que conservar.
  if (!previous || target === previous || (seen.length
    && (seen[0] >= previous.end || seen.at(-1)! < previous.first)))
    return { range: target, settled: true }
  let first = Math.max(target.first, previous.first - 1)
  let end = Math.min(target.end, previous.end + 1)
  if (seen.length) {
    first = Math.min(first, seen[0])
    end = Math.max(end, seen.at(-1)! + 1)
  }
  const settled = first <= target.first && end >= target.end
  // Conserve o que já está montado, até o limite, descartando o lado distante.
  let from = Math.min(first, previous.first), to = Math.max(end, previous.end)
  while (to - from > target.end - target.first + spare) {
    if (first - from > to - end) from++
    else if (to > end) to--
    else break
  }
  return { range: { first: from, end: to }, settled }
}

export function useViewportRows(
  svg: Ref<SVGSVGElement | undefined>,
  sheet: Ref<SheetLayout>,
  enabled: Ref<boolean>,
  zoom: () => number,
) {
  const windowed = shallowRef<{ sheet: SheetLayout; range: Window }>()
  let host: HTMLElement | undefined
  let observer: ResizeObserver | undefined
  let frame: number | undefined

  function refresh() {
    if (!enabled.value || !host || !svg.value) {
      windowed.value = undefined
      return
    }
    const current = sheet.value
    // A moldura principal já tem a escala real do gesto. Não dependa de
    // getScreenCTM incluir a transformação CSS de um SVG dividido.
    const paper = svg.value.closest<HTMLElement>('.sheet-frame')?.getBoundingClientRect()
    const matrix = paper ? undefined : svg.value.getScreenCTM()
    const scale = paper ? paper.width / current.width : matrix?.d
    const origin = paper?.top ?? matrix?.f
    const box = host.getBoundingClientRect()
    // Coordenadas do viewport rolável, não da página nem da tela inteira.
    const height = host.clientHeight
    if (scale === undefined || !Number.isFinite(scale) || scale <= 0
      || origin === undefined || !Number.isFinite(origin) || !Number.isFinite(box.top)
      || !Number.isFinite(height) || height <= 0 || matrix?.b || matrix?.c) {
      windowed.value = undefined
      return
    }
    const top = (box.top + host.clientTop - origin) / scale
    const bottom = top + height / scale
    if (!Number.isFinite(top) || !Number.isFinite(bottom)) {
      windowed.value = undefined
      return
    }
    const previous = windowed.value?.sheet === current ? windowed.value.range : undefined
    const { range, settled } = stepWindow(current.systems, { top, bottom }, previous)
    if (range !== previous && (!previous || range.first !== previous.first || range.end !== previous.end))
      windowed.value = { sheet: current, range }
    if (!settled) schedule()
  }
  function schedule() {
    if (!enabled.value || frame !== undefined) return
    frame = requestAnimationFrame(() => {
      frame = undefined
      refresh()
    })
  }
  // O zoom provisório já é aplicado em requestAnimationFrame. Atualize a
  // janela no mesmo quadro, inclusive ao afastar a folha rapidamente.
  function gestureChanged() {
    if (frame !== undefined) cancelAnimationFrame(frame)
    frame = undefined
    refresh()
  }
  function detach() {
    window.removeEventListener('resize', schedule)
    host?.removeEventListener('scroll', schedule)
    host?.removeEventListener('notker-viewport-change', gestureChanged)
    host = undefined
    observer?.disconnect()
    observer = undefined
    if (frame !== undefined) cancelAnimationFrame(frame)
    frame = undefined
  }
  function attach() {
    detach()
    if (enabled.value && svg.value) {
      host = svg.value.closest<HTMLElement>('.workspace') ?? undefined
      if (host) window.addEventListener('resize', schedule, { passive: true })
      host?.addEventListener('scroll', schedule, { passive: true })
      host?.addEventListener('notker-viewport-change', gestureChanged)
      if (host && typeof ResizeObserver !== 'undefined') {
        observer = new ResizeObserver(schedule)
        observer.observe(host)
        observer.observe(svg.value)
      }
    }
    refresh()
  }
  watch([svg, enabled], attach, { flush: 'post' })
  // Após a mudança do tamanho físico do SVG, consulte a matriz atual.
  watch([sheet, zoom], schedule, { flush: 'post' })
  onBeforeUnmount(detach)
  return computed(() => enabled.value && windowed.value?.sheet === sheet.value
    ? windowed.value.range : undefined)
}
