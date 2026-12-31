// Texto acima da pauta: na sílaba, `<alt>Solo</alt>`; em uma nota, `g[alt:Solo]h`.
import { lyricAnnotations, replaceAnnotations } from './annotations'
import type { Group } from './model'

export function aboveOfNote(group: Group, index: number) {
  for (const symbol of group.symbols)
    if (symbol.kind === 'note' && symbol.index === index)
      return symbol.chord?.rubric
        ?? symbol.extras?.find((extra) => extra.startsWith('[alt:'))?.slice(5, -1)
        ?? ''
  return ''
}
export const complexAbove = (lyric: string) =>
  (lyric.match(/<alt>/g)?.length ?? 0) > 1 || /<[^>]+>/.test(lyricAnnotations(lyric).above)

/** Troca só o texto acima da pauta. A letra e a tradução ficam como estão. */
export function withAbove(source: string, text: string, prefix?: string) {
  if (prefix && source.includes(prefix)) text = prefix + (text ? ' ' + text : '')
  const mark = text && '<alt>' + text + '</alt>'
  const pattern = /<alt>[\s\S]*?<\/alt>/g
  if (!pattern.test(source)) {
    const { lyric, translation, translationEnd } = lyricAnnotations(source)
    return replaceAnnotations(lyric, translation, text, translationEnd)
  }
  let first = true
  return source
    .replace(pattern, () => {
      const kept = first ? mark : ''
      first = false
      return kept
    })
    .trim()
}
