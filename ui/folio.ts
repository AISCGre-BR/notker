/** Projeção de uma ocorrência de canto para composição editorial.
 * Não guarda música nem páginas no projeto. CSS pode quebrar entre unidades. */
import type { BookletBlock } from './booklet'
import { bookletBefore } from './booklet'
import type { Engraving } from './engraving'
import type { FolioChant } from './folioMarkup'
import { layout, lineGap, textWidth, type SheetLayout } from './layout'
import type { MaestroDraft } from './maestro'
import type { Score } from './model'
import { printFragment, printUnitBounds, printUnitEnd } from './printGeometry'

export type FolioMusic = {
  kind: 'music'
  occurrence: string
  score: Score
  first: number
  end: number
  groups: number[]
  widthMm: number
  heightMm: number
  sheet: SheetLayout
  marks: MaestroDraft[]
}

export type FolioUnit =
  | FolioMusic
  | {
      kind: 'editorial'
      occurrence: string
      block: BookletBlock
    }
  | {
      kind: 'html'
      occurrence: string
      before: number
      index: number
      /** Fonte editorial, ainda não validada para renderização. */
      html: string
    }

/** A referência e a assinatura vêm da mesma revisão musical usada na
 * gravura. Nunca reaplique uma âncora antiga a um canto que mudou. */
export type FolioInterruption = {
  chant: FolioChant
  resolvedRef: string
  currentBasis: string
}

export type FolioSpace = {
  /** Largura útil já descontadas margens do papel e separação entre colunas. */
  widthMm: number
  /** Altura de uma página/coluna vazia, sem cabeçalho ou rodapé. */
  heightMm: number
  /** Pequeno recuo interno para sinais na borda do SVG. */
  insetMm?: number
}

function rowGroups(row: SheetLayout['systems'][number]) {
  return [
    ...new Set([
      ...(row.clefGroup === undefined ? [] : [row.clefGroup]),
      ...row.columns.map((c) => c.index),
    ]),
  ]
}

function markBounds(mark: MaestroDraft, style: Engraving) {
  const { shape } = mark
  if (shape.type === 'circle') {
    const r = lineGap * 0.97
    return { left: -r, right: r, top: -r, bottom: r }
  }
  const unit = lineGap / 100
  if (shape.type === 'text') {
    const [x, y] = shape.at.map((v) => v * unit)
    const size = lineGap * 1.35
    return {
      left: x - size * 0.15,
      right: x + textWidth(shape.text, size, style.textFont) + size * 0.2,
      top: y - size,
      bottom: y + size * 0.35,
    }
  }
  const xs = shape.points.map((p) => p[0] * unit),
    ys = shape.points.map((p) => p[1] * unit)
  const pad = lineGap * 0.15
  return {
    left: Math.min(...xs) - pad,
    right: Math.max(...xs) + pad,
    top: Math.min(...ys) - pad,
    bottom: Math.max(...ys) + pad,
  }
}

/** O compositor mede uma largura estável por ocorrência. Não escala um canto
 * pronto para encaixá-lo em uma coluna: redistribui a música nessa largura. */
export function folioUnits(
  score: Score,
  style: Engraving,
  occurrence: string,
  space: FolioSpace,
  blocks: readonly BookletBlock[] = [],
  marks: readonly MaestroDraft[] = [],
  interruption?: FolioInterruption,
): FolioUnit[] {
  const inserts = interruption?.chant.inserts ?? []
  if (interruption && interruption.chant.ref !== interruption.resolvedRef)
    throw new Error('A referência não corresponde ao canto resolvido.')
  if (
    interruption &&
    inserts.length &&
    (!interruption.chant.basis || interruption.chant.basis !== interruption.currentBasis)
  )
    throw new Error('A estrutura musical mudou. Revise as inserções do folheto.')
  for (const [index, insert] of inserts.entries()) {
    if (
      !Number.isSafeInteger(insert.before) ||
      insert.before <= 0 ||
      insert.before >= score.groups.length
    )
      throw new Error('Fronteira musical inválida.')
    if (index && insert.before < inserts[index - 1].before)
      throw new Error('As inserções devem seguir a ordem musical.')
  }
  const { widthMm, heightMm, insetMm = 1 } = space
  if (
    ![widthMm, heightMm, insetMm].every(Number.isFinite) ||
    insetMm < 0 ||
    widthMm > 500 ||
    heightMm > 500 ||
    widthMm - 2 * insetMm < 45 ||
    heightMm <= 0
  )
    throw new Error('Largura ou altura insuficiente para a partitura.')
  const sheet = layout(
    score,
    style,
    false,
    { width: widthMm, margin: insetMm },
    undefined,
    new Set([...blocks.map((block) => block.before), ...inserts.map((insert) => insert.before)]),
  )
  const rows = sheet.systems
  if (!rows.length) throw new Error('A partitura não tem pautas.')
  if (rows.some((row) => row.stretch < 1 - 1e-6 || row.left >= row.right))
    throw new Error('A pauta ficou estreita demais. Aumente a largura ou ajuste a gravura.')
  const unit = sheet.width / widthMm
  const padding = Math.max(unit * 0.75, sheet.textSize * 0.15)
  const result: FolioUnit[] = []
  const placed = new Set<number>()
  const placedInserts = new Set<number>()
  const marksByNote = new Map<number, MaestroDraft[]>()
  for (const mark of marks) {
    const list = marksByNote.get(mark.note) ?? []
    list.push(mark)
    marksByNote.set(mark.note, list)
  }
  for (let first = 0; first < rows.length;) {
    const end = printUnitEnd(sheet, first, Number(style.initialLines))
    const before = bookletBefore(rows[first])
    for (const block of blocks.filter((b) => b.before === before)) {
      result.push({ kind: 'editorial', occurrence, block })
      placed.add(block.id)
    }
    // Os blocos legados vêm primeiro quando compartilham uma fronteira.
    // Inserções HTML são externas ao SVG e pertencem apenas à ocorrência.
    if (first > 0)
      for (const [index, insert] of inserts.entries()) {
        if (insert.before !== before) continue
        result.push({ kind: 'html', occurrence, before, index, html: insert.html })
        placedInserts.add(index)
      }
    let { top, bottom } = printUnitBounds(sheet, first, end)
    // A gravura usa a linha de base dos cabeçalhos/capitular. Reserve também
    // a área dos caracteres que se estendem acima ou abaixo dela.
    if (first === 0) {
      for (const heading of sheet.headings) {
        top = Math.min(top, sheet.margin + heading.y - heading.size)
        bottom = Math.max(bottom, sheet.margin + heading.y + heading.size * 0.35)
      }
      if (sheet.initial) {
        top = Math.min(top, sheet.initialY - sheet.initialSize * 0.85)
        bottom = Math.max(bottom, sheet.initialY + sheet.initialSize * 0.25)
      }
      if (sheet.annotation && sheet.initialIndex >= 0) {
        top = Math.min(top, sheet.modeY - sheet.modeSize)
        bottom = Math.max(bottom, sheet.modeY + sheet.modeSize * 0.35)
      }
    }
    const selectedMarks: MaestroDraft[] = []
    for (const row of rows.slice(first, end)) {
      // Os custos automáticos são posicionados depois do cálculo da pauta.
      if (style.notes && row.custos !== undefined) {
        top = Math.min(top, row.y + row.custos - lineGap)
        bottom = Math.max(bottom, row.y + row.custos + lineGap)
      }
      for (const col of row.columns) {
        // Descendentes de letras maiores precisam de mais altura que a nominal.
        bottom = Math.max(bottom, row.y + row.lyricY + col.size * 0.35)
        if (col.translation)
          bottom = Math.max(bottom, row.y + col.translationY + col.translationSize * 0.35)
        for (const glyph of col.glyphs) {
          if (style.notes && glyph.custos !== undefined) {
            top = Math.min(top, row.y + glyph.y + glyph.custos - lineGap)
            bottom = Math.max(bottom, row.y + glyph.y + glyph.custos + lineGap)
          }
          if (glyph.symbol.kind !== 'note') continue
          for (const mark of marksByNote.get(glyph.symbol.index) ?? []) {
            selectedMarks.push(mark)
            const bounds = markBounds(mark, style)
            const x = col.x + glyph.x * row.stretch,
              y = row.y + glyph.y
            if (x + bounds.left * row.stretch < 0 || x + bounds.right * row.stretch > sheet.width)
              throw new Error('Uma marcação do maestro ultrapassa a largura disponível.')
            top = Math.min(top, y + bounds.top)
            bottom = Math.max(bottom, y + bounds.bottom)
          }
        }
      }
    }
    const height = bottom - top + 2 * padding
    if (!Number.isFinite(height) || height <= 0 || height > heightMm * unit)
      throw new Error('A partitura precisa de mais altura para acomodar as pautas.')
    result.push({
      kind: 'music',
      occurrence,
      score,
      first,
      end,
      groups: rows.slice(first, end).flatMap(rowGroups),
      widthMm,
      heightMm: height / unit,
      sheet: printFragment(sheet, first, end, padding - top, height),
      marks: selectedMarks,
    })
    first = end
  }
  if (blocks.some((block) => !placed.has(block.id)))
    throw new Error('Um bloco editorial não cabe entre as pautas atuais.')
  if (placedInserts.size !== inserts.length)
    throw new Error('Uma inserção não cabe nessa fronteira. Revise a capitular ou a posição.')
  return result
}
