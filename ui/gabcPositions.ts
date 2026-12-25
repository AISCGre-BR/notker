import type { Range } from './model'

// Índices UTF-16 no texto com LF que a textarea mostra. O Rust distingue
// notas de claves, acidentes, comentários, diretivas e campos NABC.
export type Span = [number, number]
export type SourceGroup = { lyric: Span; notes: Span[]; end: number }

export function notesAt(groups: SourceGroup[], start: number, end: number, typed = false) {
  let first: number | undefined
  let last = 0
  let index = 0
  for (const group of groups) {
    if (group.lyric[0] > end) break
    if (group.end > start && group.notes.length) {
      const [from, to] = group.lyric
      if (start === end) {
        if (start >= from && start <= to) return { first: index, last: index }
        // Ao terminar de digitar, o cursor fica imediatamente após a nota.
        // Um clique entre duas notas indica a nota à direita.
        const pos = typed || start === group.end - 1 ? start - 1 : start
        const hit = group.notes.findIndex(([a, b]) => a <= pos && pos < b)
        if (hit !== -1) return { first: index + hit, last: index + hit }
        return
      }
      const lyric = from < to && start < to && end > from
      for (const [i, [a, b]] of group.notes.entries()) {
        if (lyric || (a < end && b > start)) {
          first ??= index + i
          last = index + i
        }
      }
    }
    index += group.notes.length
  }
  if (first !== undefined) return { first, last }
}

export function sourceSelection(notes: Span[], selected: number, range?: Range) {
  const first = notes[range?.first ?? selected]
  const last = notes[range?.last ?? selected]
  if (first && last) return [first[0], last[1]] as Span
}

export function errorSpan(text: string, message: string): Span | undefined {
  const match = /linha (\d+)(?:, coluna (\d+))?/i.exec(message)
  if (!match) return
  const lines = text.split('\n')
  const i = Math.min(lines.length, Number(match[1])) - 1
  if (i < 0) return
  const from = i ? lines.slice(0, i).join('\n').length + 1 : 0
  if (!match[2]) return [from, from + lines[i].length]
  // A mensagem usa caracteres Unicode e a textarea conta unidades UTF-16.
  const chars = Array.from(lines[i])
  const column = Number(match[2]) - 1
  const start = from + chars.slice(0, column).join('').length
  return [start, start + (chars[column]?.length ?? 0)]
}
