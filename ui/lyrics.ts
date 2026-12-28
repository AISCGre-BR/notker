// A letra inteira em um texto só, escrito em sílabas como a tradução.
import { symbolsShown, symbolsTyped } from './markup'
import { plainText, type Group } from './model'
import { bareLyric, withLyric } from './textInk'
import { invalidSign, phrases, placeSyllables, type Slot } from './translation'

export type LyricChange = { group: number; lyric: string; joined: boolean; append?: boolean }

export function lyricFields(groups: Group[]) {
  return groups.flatMap(({ lyric, joined, symbols }, group) => {
    const notes = symbols.filter((s) => s.kind === 'note')
    // Rubricas com texto continuam editáveis, mas não recebem sílabas ao avançar.
    const musical = notes.length > 0 || !symbols.length
    if (!musical && !lyric) return []
    return [{ group, lyric: bareLyric(lyric), joined, musical, notes }]
  })
}

/** Os lugares da letra: grupos com notas, mesmo sem letra, e sílabas que ainda esperam as notas. */
export const lyricSlots = (groups: Group[]) =>
  phrases(groups, (group) => !group.symbols.length || group.symbols.some((s) => s.kind === 'note'))

/** Como a sílaba aparece no texto. O hífen que faz parte dela vira `‑`, que não separa. */
const shown = (lyric: string) =>
  plainText(symbolsShown(lyric)).trim().replace(/\s+/g, '~').replace(/-/g, '‑') || '_'
const typed = (piece: string) =>
  piece === '_' ? '' : symbolsTyped(piece.replace(/~/g, ' ').replace(/‑/g, '-').trim())

/** Uma palavra pode atravessar barras: ela continua se nenhum grupo do caminho começa outra. */
const continues = (groups: Group[], from: Slot, to: Slot) =>
  groups.slice(from.group + 1, to.group + 1).every((group) => group.joined)

export function writtenLyrics(groups: Group[]) {
  const lines: string[] = []
  const list = lyricSlots(groups)
  for (const [i, slot] of list.entries()) {
    const next = list[i + 1]
    const line = lines[slot.phrase] ?? ''
    lines[slot.phrase] =
      line +
      (line && !line.endsWith('-') ? ' ' : '') +
      shown(groups[slot.group].lyric) +
      (next && continues(groups, slot, next) ? '-' : '')
  }
  return Array.from(lines, (line = '') => line.replace(/(?:(?:^| |(?<=-))_)+$/, ''))
    .join('\n')
    .trimEnd()
}

/** Liga cada sílaba escrita à que ela era, para a formatação seguir com ela quando muda de nota. */
function match(old: string[], now: string[]) {
  const from = new Map<number, number>()
  let start = 0
  while (start < old.length && start < now.length && old[start] === now[start]) from.set(start, start++)
  let a = old.length
  let b = now.length
  while (a > start && b > start && old[a - 1] === now[b - 1]) from.set(--b, --a)
  // A maior sequência em comum do trecho que mudou.
  const size = Array.from({ length: a - start + 1 }, () => new Array<number>(b - start + 1).fill(0))
  for (let i = a - start - 1; i >= 0; i--)
    for (let j = b - start - 1; j >= 0; j--)
      size[i][j] =
        old[start + i] === now[start + j]
          ? size[i + 1][j + 1] + 1
          : Math.max(size[i + 1][j], size[i][j + 1])
  for (let i = 0, j = 0; i < a - start && j < b - start; ) {
    if (old[start + i] === now[start + j]) from.set(start + j++, start + i++)
    else if (size[i + 1][j] >= size[i][j + 1]) i++
    else j++
  }
  return from
}

/** O que muda na peça para a letra ficar como no texto. */
export function lyricDraft(text: string, groups: Group[]) {
  const list = lyricSlots(groups)
  const { placed, excess } = placeSyllables(text, list)
  const at = new Map(list.map((slot, i) => [slot.group, i]))
  const pieces = list.map(() => '_')
  const hyphens = new Map<number, boolean>()
  for (const { group, start, end } of placed) {
    const word = text.slice(start, end)
    pieces[at.get(group)!] = word.replace(/-$/, '') || '_'
    hyphens.set(at.get(group)!, word.endsWith('-'))
  }
  const old = list.map((slot) => shown(groups[slot.group].lyric))
  const from = match(old, pieces)
  let invalid: string | undefined
  const changes = new Map<number, LyricChange>()
  const set = (group: number, lyric: string, joined: boolean) => {
    const source = groups[group]
    if (lyric === source.lyric && joined === source.joined) changes.delete(group)
    else changes.set(group, { group, lyric, joined })
  }
  for (const [i, slot] of list.entries()) {
    const source = groups[slot.group]
    let bare = bareLyric(source.lyric)
    const origin = from.get(i)
    if (pieces[i] !== old[i]) {
      if (origin !== undefined) bare = bareLyric(groups[list[origin].group].lyric)
      else {
        invalid ??= invalidSign(pieces[i])
        const next = typed(pieces[i])
        const before = typed(old[i])
        // Corrigir a grafia de uma sílaba em itálico não tira o itálico.
        bare = next && before && bare.split(before).length === 2 ? bare.replace(before, () => next) : next
      }
    }
    let { joined } = source
    const previous = list[i - 1]
    // Uma sílaba apagada no fim da linha não deixa um hífen solto na anterior.
    if (previous && hyphens.has(i - 1) && (hyphens.has(i) || old[i] !== '_')) {
      const wanted = hyphens.get(i - 1)!
      if (wanted !== continues(groups, previous, slot)) {
        joined = wanted
        if (wanted)
          for (let g = previous.group + 1; g < slot.group; g++) set(g, groups[g].lyric, true)
      }
    }
    set(slot.group, withLyric(source.lyric, bare), joined)
  }
  return { changes: [...changes.values()].sort((a, b) => a.group - b.group), excess, invalid }
}

export function withChanges(groups: Group[], changes: LyricChange[]) {
  const next = [...groups]
  for (const { group, lyric, joined } of changes) next[group] = { ...next[group], lyric, joined }
  return next
}
