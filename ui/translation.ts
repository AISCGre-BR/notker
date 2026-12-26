// A tradução da peça inteira. No GABC, cada trecho fica na sílaba acima dele: `Ky[Senhor](g)`.
import { annotationText, lyricAnnotations } from './annotations'
import type { LyricChange } from './lyrics'
import { plainText, type Group } from './model'

type Word = { group: number; weight: number }
export type Phrase = { lyric: string; translation: string; words: Word[] }

/** As frases terminam nas barras menor, maior e final. */
export function phrases(groups: Group[]): Phrase[] {
  const found: Phrase[] = []
  let phrase: Phrase = { lyric: '', translation: '', words: [] }
  for (const [index, group] of groups.entries()) {
    const text = plainText(group.lyric).trim()
    const notes = group.symbols.filter((s) => s.kind === 'note').length
    const translation = annotationText(lyricAnnotations(group.lyric).translation).trim()
    if (translation) phrase.translation += (phrase.translation && ' ') + translation
    // Asteriscos e indicações sob as barras não se traduzem.
    if (notes) {
      const word = phrase.words.at(-1)
      if (word && (group.joined || !text)) word.weight += text.length + notes
      else phrase.words.push({ group: index, weight: text.length + notes })
      if (text) phrase.lyric += (phrase.lyric && !group.joined ? ' ' : '') + text
    }
    const ends = group.symbols.some((s) => s.kind === 'division' && /^[;:]/.test(s.sign))
    if (ends && phrase.words.length) {
      found.push(phrase)
      phrase = { lyric: '', translation: '', words: [] }
    }
  }
  if (phrase.words.length) found.push(phrase)
  else if (phrase.translation && found.length)
    found.at(-1)!.translation += (found.at(-1)!.translation && ' ') + phrase.translation
  return found
}

/** Uma linha por frase. As que não têm tradução ficam vazias. */
export const written = (list: Phrase[]) =>
  list.some((p) => p.translation) ? list.map((p) => p.translation).join('\n') : ''

/** Divide os itens em blocos seguidos, proporcionais às partes e nunca vazios. */
function split<T>(items: T[], weight: (item: T) => number, shares: number[]): T[][] {
  const total = items.reduce((sum, item) => sum + weight(item), 0)
  const whole = shares.reduce((sum, share) => sum + share, 0)
  const blocks: T[][] = []
  let from = 0
  let used = 0
  let target = 0
  for (const [i, share] of shares.entries()) {
    target += (share / whole) * total
    const last = items.length - (shares.length - 1 - i)
    let to = from + 1
    used += weight(items[from])
    while (to < last && (i === shares.length - 1 || used + weight(items[to]) / 2 <= target))
      used += weight(items[to++])
    blocks.push(items.slice(from, to))
    from = to
  }
  return blocks
}

/** O texto que cabe a cada frase, na ordem delas. */
export function assign(text: string, list: Phrase[]): string[] {
  const lines = text.trimEnd().split('\n').map((line) => line.trim().replace(/\s+/g, ' '))
  if (lines.length === list.length) return lines
  const filled = lines.filter(Boolean)
  if (!filled.length || !list.length) return list.map(() => '')
  const weight = (phrase: Phrase) => phrase.words.reduce((sum, word) => sum + word.weight, 0)
  if (filled.length >= list.length)
    return split(filled, (line) => line.length, list.map(weight)).map((block) => block.join(' '))
  return split(list, weight, filled.map((line) => line.length)).flatMap((block, i) => {
    const words = filled[i].split(' ')
    if (words.length < block.length) return block.map((_, k) => words[k] ?? '')
    return split(words, (word) => word.length + 1, block.map(weight)).map((part) => part.join(' '))
  })
}

/** Reparte as palavras da tradução pelas palavras cantadas de cada frase. */
export function distribute(text: string, list: Phrase[]) {
  const parts = new Map<number, string>()
  for (const [i, line] of assign(text, list).entries()) {
    if (!line) continue
    const words = line.split(' ')
    const sung = list[i].words
    if (words.length >= sung.length)
      split(words, (word) => word.length + 1, sung.map((word) => word.weight)).forEach((block, k) =>
        parts.set(sung[k].group, block.join(' ')),
      )
    else
      split(sung, (word) => word.weight, words.map((word) => word.length + 1)).forEach((block, k) =>
        parts.set(block[0].group, words[k]),
      )
  }
  return parts
}

/** Troca só a tradução da sílaba. A letra e o texto acima da pauta ficam como estão. */
export function withTranslation(source: string, translation: string) {
  let text = ''
  for (let i = 0; i < source.length;) {
    const literal = /^(?:\$[\s\S]|<(v|sp|alt)>[\s\S]*?<\/\1>)/.exec(source.slice(i))
    const note = /^\[(?:\$[\s\S]|[^\]$])*\]/.exec(source.slice(i))
    if (literal) text += literal[0]
    else if (!note) text += source[i]
    i += (literal ?? note)?.[0].length ?? 1
  }
  return text.trim() + (translation && '[' + translation + ']')
}

export function translationChanges(text: string, groups: Group[]): LyricChange[] {
  const parts = distribute(text, phrases(groups))
  return groups.flatMap(({ lyric, joined }, group) => {
    const wanted = parts.get(group) ?? ''
    const { translation, translationEnd } = lyricAnnotations(lyric)
    if (annotationText(translation).trim() === wanted && !translationEnd) return []
    return [{ group, lyric: withTranslation(lyric, wanted), joined }]
  })
}
