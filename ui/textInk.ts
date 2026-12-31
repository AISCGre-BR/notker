// Cor e tamanho dos textos selecionados na folha.
import { aboveOfNote, complexAbove, withAbove } from './above'
import { lyricAnnotations, replaceAnnotations } from './annotations'
import { readEraseKey } from './eraser'
import { readInk, stripInk, withInk, type Ink } from './ink'
import type { Group, Operation } from './model'
import { groupOf } from './selection'

const kinds = ['lyric', 'above', 'aboveNote', 'translation'] as const
export type InkKind = (typeof kinds)[number]
export function inkKind(key: string) {
  const { kind } = readEraseKey(key)
  return kinds.find((item) => item === kind)
}
function sourceOf(key: string, groups: Group[]) {
  const target = readEraseKey(key)
  const at = groupOf(target, groups)
  if (at === undefined || !groups[at]) return ''
  if (target.kind === 'aboveNote') return aboveOfNote(groups[at], target.index)
  if (target.kind === 'above' && groups[at].chord) return groups[at].chord!.rubric
  const parts = lyricAnnotations(groups[at].lyric)
  return parts[target.kind as 'lyric' | 'above' | 'translation']
}
export const inkOf = (key: string, groups: Group[]) => readInk(sourceOf(key, groups))

/** Uma sílaba com a letra, o texto acima e a tradução selecionados muda de uma vez. */
export function inkOperations(keys: string[], patch: Ink, groups: Group[]) {
  const lyrics = new Map<number, string>()
  const operations: Operation[] = []
  for (const key of keys) {
    const kind = inkKind(key)
    const target = readEraseKey(key)
    const at = groupOf(target, groups)
    if (!kind || at === undefined || !groups[at]) continue
    const source = sourceOf(key, groups)
    const inked = withInk(
      source,
      { ...readInk(source), ...patch },
      kind === 'lyric' || kind === 'translation',
    )
    if (inked === source) continue
    if (target.kind === 'aboveNote') {
      operations.push({
        type: 'noteExtra',
        index: target.index,
        kind: 'above',
        value: '[alt:' + inked + ']',
      })
      continue
    }
    const lyric = lyrics.get(at) ?? groups[at].lyric
    if (kind === 'above') {
      if (!complexAbove(lyric)) lyrics.set(at, withAbove(lyric, inked, groups[at].chord?.prefix))
      continue
    }
    const { lyric: letters, translation, above, translationEnd } = lyricAnnotations(lyric)
    // Partes repetidas só se separam em Código.
    if (!canonical(lyric)) continue
    lyrics.set(
      at,
      kind === 'lyric'
        ? replaceAnnotations(inked, translation, above, translationEnd)
        : replaceAnnotations(letters, inked, above, translationEnd),
    )
  }
  for (const [group, lyric] of lyrics) operations.push({ type: 'eraseText', group, lyric })
  return operations
}

/** Diz se a letra e as anotações podem ser separadas e juntadas de novo sem mudar o arquivo. */
function canonical(source: string) {
  const { lyric, translation, above, translationEnd } = lyricAnnotations(source)
  const parts = replaceAnnotations(lyric, translation, above, translationEnd)
  const sorted = (text: string) => [...text].sort().join('')
  return sorted(parts) === sorted(source) && (source.match(/<alt>/g)?.length ?? 0) < 2
}
/** Só a letra cantada, como ela aparece para quem a escreve. */
export function bareLyric(source: string) {
  return canonical(source) ? stripInk(lyricAnnotations(source).lyric) : source
}
/** Troca a letra e conserva a cor dela, o texto acima e a tradução. */
export function withLyric(source: string, lyric: string) {
  if (!canonical(source) || bareLyric(source) === lyric) return canonical(source) ? source : lyric
  const old = lyricAnnotations(source)
  const next = lyricAnnotations(lyric)
  return replaceAnnotations(
    withInk(next.lyric, readInk(old.lyric), true),
    next.translation || old.translation,
    next.above || old.above,
    next.translationEnd || old.translationEnd,
  )
}
