import type { Engraving } from './engraving'
import { layout, textWidth, type SheetLayout } from './layout'
import type { Score } from './model'
import { bookletBefore, bookletImageSize, wrapBookletText, type BookletBlocks, type PrintedBlock } from './booklet'

export function printDefaults(style: Engraving) {
  return {
    width: 210,
    height: 297,
    margin: style.margin / 5,
    header: '',
    footer: '',
    numbered: true,
    separate: false,
  }
}
export type PrintOptions = ReturnType<typeof printDefaults>
type Fragment = { score: Score; sheet: SheetLayout }
type Label = { text: string; x: number; y: number; size: number; anchor: string }
export type PrintPage = { width: number; height: number; fragments: Fragment[]; labels: Label[]; blocks: PrintedBlock[] }

export function paginate(
  scores: Score[],
  style: Engraving,
  paper: PrintOptions,
  breaks: Set<string>,
  blocks?: BookletBlocks,
) {
  const { width, height, margin, header, footer, numbered } = paper
  if (
    ![width, height, margin].every(Number.isFinite) ||
    width < 80 ||
    height < 80 ||
    width > 500 ||
    height > 500
  )
    throw new Error('Informe largura e altura de 80 a 500 mm e uma margem em milímetros.')
  if (margin < 0 || Math.min(width, height) - 2 * margin < 45)
    throw new Error('Ajuste as margens para deixar ao menos 45 mm de área útil.')
  if (!scores.length) throw new Error('Adicione uma peça para imprimir.')
  const sheets = scores.map((score) => layout(score, style, false, paper, undefined, new Set(blocks?.get(score)?.map(b => b.before))))
  const unit = sheets[0].width / width
  const top = (margin + (header.trim() ? 8 : 0)) * unit
  const limit = (height - margin - (numbered || footer.trim() ? 8 : 0)) * unit
  const pages: PrintPage[] = []
  const choices: { key: string; label: string; page: number }[] = []
  const gaps: { piece: number; before: number; row: number; page: number }[] = []
  let used = top
  function newPage(): PrintPage {
    used = top
    const result = { width: width * unit, height: height * unit, fragments: [], labels: [], blocks: [] }
    pages.push(result)
    return result
  }
  let page = newPage()
  const hasContent = () => !!(page.fragments.length || page.blocks.length)
  function placeBlock(block: NonNullable<ReturnType<BookletBlocks['get']>>[number]) {
    const space = (width - margin * 2) * unit
    if (block.kind === 'text') {
      const size = 3.8 * unit, leading = size * 1.42
      for (const line of wrapBookletText(block.text, space, size, style.textFont)) {
        if (used + leading > limit && hasContent()) page = newPage()
        if (used + leading > limit) throw new Error('O texto não cabe na página.')
        page.blocks.push({ kind: 'text', text: line, x: margin * unit, y: used + size, size })
        used += leading
      }
    } else {
      const { width: w, height: h } = bookletImageSize(block, space, limit - top)
      if (used + h > limit && hasContent()) page = newPage()
      page.blocks.push({ kind: 'image', src: block.src, x: (width * unit - w) / 2, y: used, width: w, height: h })
      used += h
    }
    used += 2 * unit
  }
  for (const [piece, sheet] of sheets.entries()) {
    const score = scores[piece]
    const rows = sheet.systems
    if (!rows.length)
      throw new Error(`A peça ${piece + 1} não tem pautas. Remova-a da lista de impressão.`)
    if (rows.some((row) => row.stretch <= 0 || row.left >= row.right))
      throw new Error('A pauta ficou estreita demais. Reduza as margens ou o tamanho da partitura.')
    const placed = new Set<number>()
    let fragment: SheetLayout | undefined
    let offset = 0
    for (let i = 0; i < rows.length;) {
      // A primeira capitular pode ocupar duas pautas que precisam ficar juntas.
      const end =
        i === 0 && sheet.initial
          ? Math.min(rows.length, Math.max(1, Number(style.initialLines)))
          : i + 1
      const before = bookletBefore(rows[i])
      // A capitular de várias pautas permanece indivisível. Os blocos só
      // existem nas fronteiras de sistemas; nunca entram entre neumas.
      const between = blocks?.get(score)?.filter(block => block.before === before) ?? []
      if (i > 0 || piece > 0 || between.length) {
        if (between.length) {
          used += 3 * unit
          for (const block of between) { placeBlock(block); placed.add(block.id) }
          fragment = undefined
        }
        gaps.push({ piece, before, row: i + 1, page: pages.length })
      }
      const first = rows[i],
        last = rows[end - 1]
      const start = i === 0 ? sheet.margin : first.y - first.ascent
      const bottom = last.y + last.lyricY + last.below + sheet.textSize * 0.35
      const key = piece + ':' + i
      if (!fragment) offset = used + (hasContent() ? 6 * unit : 0) - start
      if (
        hasContent() &&
        (breaks.has(key) || (paper.separate && i === 0) || bottom + offset > limit)
      ) {
        page = newPage()
        offset = top - start
        fragment = undefined
      }
      if (bottom + offset > limit)
        throw new Error(
          `A peça ${piece + 1} precisa de mais altura. Aumente o papel ou diminua as margens.`,
        )
      if (piece || i)
        choices.push({ key, label: `Peça ${piece + 1} · pauta ${i + 1}`, page: pages.length })
      if (!fragment) {
        fragment = {
          ...sheet,
          systems: [],
          height: page.height,
          margin: sheet.margin + offset,
          initialY: sheet.initialY + offset,
          modeY: sheet.modeY + offset,
          initial: i ? '' : sheet.initial,
          annotation: i ? '' : sheet.annotation,
          headings: i ? [] : sheet.headings,
        }
        page.fragments.push({ score, sheet: fragment })
      }
      for (const row of rows.slice(i, end)) fragment.systems.push({ ...row, y: row.y + offset })
      used = bottom + offset
      i = end
    }
    if (blocks?.get(score)?.some(block => !placed.has(block.id)))
      throw new Error('Um bloco não cabe entre as pautas atuais. Remova-o ou ajuste o papel ou a capitular.')
  }
  for (const [index, p] of pages.entries()) {
    const y = height - margin - 1.3
    function label(text: string, x: number, baseline: number, space: number, anchor = 'middle') {
      if (!text.trim()) return
      const size = unit * Math.min(3.8, space / Math.max(1, textWidth(text, 1, style.textFont)))
      p.labels.push({ text: text.trim(), x: x * unit, y: baseline * unit, size, anchor })
    }
    const available = width - 2 * margin
    const reserved = numbered ? Math.min(32, available * 0.4) : 0
    label(header, width / 2, margin + 3.5, available)
    label(footer, (width - reserved) / 2, y, available - reserved)
    if (numbered) label(`${index + 1} / ${pages.length}`, width - margin, y, reserved - 2, 'end')
  }
  return { pages, choices, gaps }
}
