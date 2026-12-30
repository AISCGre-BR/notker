import { t } from './i18n'
// Localização léxica de campos: somente separadores fora de comentários,
// escapes e diretivas. Depois de N camadas volta a ser GABC.
export function musicFields(text: string) {
  const delimiter = /^\s*%%+\s*$/m.exec(text)

  const layers = Number(
    /^\s*nabc-lines\s*:\s*(\d+)\s*;/im.exec(text.slice(0, delimiter?.index ?? 0))?.[1] ?? 1,
  )
  const result: { start: number; end: number; layer: number }[] = []
  let start = -1,
    field = 0,
    bracket = false,
    comment = false
  for (let i = delimiter ? delimiter.index + delimiter[0].length : 0; i < text.length; i++) {
    const c = text[i]
    if (c === '\n') comment = false
    if (comment) continue
    if (c === '$') {
      i++
      continue
    }
    if (c === '%') {
      comment = true
      continue
    }
    if (start < 0) {
      if (c === '(') {
        start = i + 1
        field = 0
        bracket = false
      }
      continue
    }
    if (c === '[') bracket = true
    if (c === ']') bracket = false
    if (bracket) continue
    if (c === '|' || c === ')') {
      result.push({ start, end: i, layer: (field % (layers + 1)) - 1 })
      if (c === ')') start = -1
      else {
        start = i + 1
        field++
      }
    }
  }
  if (start >= 0) result.push({ start, end: text.length, layer: (field % (layers + 1)) - 1 })
  return result
}
export function nabcContext(text: string, at: number) {
  const field = musicFields(text).find((f) => f.layer >= 0 && f.start <= at && at <= f.end)
  if (!field) return
  return field
}
export function noteTooltip(text: string, at: number, notes: [number, number][]) {
  const note = notes.find(([a, b]) => a <= at && at < b)
  if (!note) return
  const letter = text[note[0]]?.toLowerCase()
  if (!letter || !'abcdefghijklmnp'.includes(letter)) return
  let key = 'c',
    line = 4,
    flat = false
  for (const field of musicFields(text)) {
    if (field.start > at) break
    if (field.layer !== -1) continue
    for (const match of text
      .slice(field.start, Math.min(at, field.end))
      .replace(/\[[^\]]*\]|%[^\n]*/g, ' ')
      .matchAll(/(?:^|[^a-zA-Z])([cf])(b?)([1-5])(?![0-9])/g)) {
      key = match[1]
      flat = !!match[2]
      line = Number(match[3])
    }
  }
  const position = 'abcdefghijklmnp'.indexOf(letter)
  const root = 2 * line + 1 // linha inferior = d (3); cada linha acrescenta dois graus
  const degree = (((position - root + (key === 'f' ? 3 : 0)) % 7) + 7) % 7
  return (
    t('nota') + " '" +
    letter +
    "' · " +
    t(['dó', 'ré', 'mi', 'fá', 'sol', 'lá', 'si'][degree]) +
    ' (' + t('clave') + ' ' +
    key +
    (flat ? 'b' : '') +
    line +
    ')'
  )
}
