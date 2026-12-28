// A tradução escrita em sílabas, como a letra no GABC: hífen dentro da palavra, espaço entre
// palavras. Cada sílaba fica sob uma sílaba cantada, na ordem: `Ky[Se-](g)ri[nhor](g)`.
import { annotationText, lyricAnnotations } from './annotations'
import { readInk, withInk } from './ink'
import type { LyricChange } from './lyrics'
import { plainText, type Group } from './model'

export type Slot = { group: number; phrase: number }
const current = (group: Group) => annotationText(lyricAnnotations(group.lyric).translation).trim()

/** Os grupos que recebem texto. As frases terminam nas barras menor, maior e final. */
export function phrases(groups: Group[], takes: (group: Group) => boolean): Slot[] {
  const found: Slot[] = []
  let phrase = 0
  for (const [index, group] of groups.entries()) {
    if (takes(group)) found.push({ group: index, phrase })
    const ends = group.symbols.some((s) => s.kind === 'division' && /^[;:]/.test(s.sign))
    if (ends && found.at(-1)?.phrase === phrase) phrase++
  }
  return found
}
/** As sílabas cantadas. Um melisma sem letra e os asteriscos sob as barras não recebem tradução. */
export const slots = (groups: Group[]) =>
  phrases(
    groups,
    (group) =>
      (group.symbols.some((s) => s.kind === 'note') && !!plainText(group.lyric).trim()) || !!current(group),
  )

/** O texto que descreve a tradução atual, com uma linha para cada frase. */
export function written(groups: Group[]) {
  const lines: string[] = []
  for (const slot of slots(groups)) {
    const piece = current(groups[slot.group]).replace(/\s+/g, '~') || '_'
    const line = lines[slot.phrase] ?? ''
    lines[slot.phrase] = line + (line && !line.endsWith('-') ? ' ' : '') + piece
  }
  return Array.from(lines, (line = '') => line.replace(/(?:(?:^| )_)+$/, ''))
    .join('\n')
    .trimEnd()
}

/** O primeiro sinal que o GABC usa com outro sentido e que a tradução não pode ter. */
export const invalidSign = (text: string) => /[()[\]{}\\<>%$]/.exec(text)?.[0]

export type Placed = { group: number; text: string; start: number; end: number }
/**
 * Encaixa cada sílaba. `_` pula uma sílaba cantada, `~` é um espaço que não passa adiante e uma
 * linha nova começa na frase seguinte.
 */
export function placeSyllables(text: string, list: Slot[]) {
  const placed: Placed[] = []
  let excess = 0
  let next = 0
  let offset = 0
  let lineStart = 0
  for (const [i, line] of text.split('\n').entries()) {
    if (i) {
      const phrase = list[lineStart]?.phrase
      const start = phrase === undefined ? -1 : list.findIndex((slot) => slot.phrase > phrase)
      next = Math.max(next, start < 0 ? list.length : start)
    }
    lineStart = next
    for (const word of line.matchAll(/[^\s-]+-?|-/g)) {
      const slot = list[next++]
      if (!slot) {
        excess++
        continue
      }
      const start = offset + word.index
      const piece = word[0] === '_' ? '' : word[0].replace(/~/g, ' ').trim()
      placed.push({ group: slot.group, text: piece, start, end: start + word[0].length })
    }
    offset += line.length + 1
  }
  return { placed, excess }
}

/** Troca só a tradução da sílaba. A letra e o texto acima da pauta ficam como estão. */
export function withTranslation(source: string, translation: string, keepEnd = false) {
  let text = ''
  let ends = false
  for (let i = 0; i < source.length;) {
    const literal = /^(?:\$[\s\S]|<(v|sp|alt)>[\s\S]*?<\/\1>)/.exec(source.slice(i))
    const note = /^\[(?:\$[\s\S]|[^\]$])*\]/.exec(source.slice(i))
    if (literal) text += literal[0]
    else if (!note) text += source[i]
    else if (note[0] === '[/]') ends = true
    i += (literal ?? note)?.[0].length ?? 1
  }
  return text.trim() + (translation && '[' + translation + ']') + (ends && keepEnd ? '[/]' : '')
}

export function translationChanges(text: string, groups: Group[]): LyricChange[] {
  const wanted = new Map(placeSyllables(text, slots(groups)).placed.map((p) => [p.group, p.text]))
  // `[/]` centraliza uma tradução longa. Ele só fica enquanto ela for a mesma.
  let changed = false
  return groups.flatMap((source, group) => {
    const { lyric, joined } = source
    const now = current(source)
    const next = wanted.get(group) ?? ''
    if (now || next) changed = now !== next
    const { translation, translationEnd } = lyricAnnotations(lyric)
    if (now === next && !(translationEnd && changed)) return []
    const kept = now === next ? translation : withInk(next, readInk(translation), true)
    return [{ group, lyric: withTranslation(lyric, kept, !changed), joined }]
  })
}
