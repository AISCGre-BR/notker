import type { SheetLayout } from './layout'

/** Uma capitular e as pautas que ela abrange formam uma unidade de impressão. */
export function printUnitEnd(sheet: SheetLayout, first: number, initialLines: number) {
  return first === 0 && sheet.initial
    ? Math.min(sheet.systems.length, Math.max(1, initialLines))
    : first + 1
}

export function printUnitBounds(sheet: SheetLayout, first: number, end: number) {
  const row = sheet.systems[first],
    last = sheet.systems[end - 1]
  return {
    top: first === 0 ? sheet.margin : row.y - row.ascent,
    bottom: last.y + last.lyricY + last.below + sheet.textSize * 0.35,
  }
}

/** Recorta sistemas sem alterar a geometria interna nem os índices musicais.
 * A margem horizontal continua fixa mesmo quando o título desce na página. */
export function printFragment(
  sheet: SheetLayout,
  first: number,
  end: number,
  offset: number,
  height: number,
): SheetLayout {
  return {
    ...sheet,
    systems: sheet.systems.slice(first, end).map((row) => ({ ...row, y: row.y + offset })),
    height,
    initialY: sheet.initialY + offset,
    modeY: sheet.modeY + offset,
    initial: first ? '' : sheet.initial,
    annotation: first ? '' : sheet.annotation,
    headings: first ? [] : sheet.headings.map((line) => ({ ...line, y: line.y + offset })),
  }
}
