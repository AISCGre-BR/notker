// A borracha apaga qualquer elemento da folha. Cada um diz o que é em `data-erase`.
import { lyricAnnotations, replaceAnnotations } from './annotations'
import { withAbove } from './above'
import { readUnit } from './nabcEdit'
import { groupControls, type Group, type Operation } from './model'
import { withTranslation } from './translation'

const marks = ['mora', 'horizontal', 'vertical', 'special'] as const
export type EraseTarget =
  | { kind: 'note' | (typeof marks)[number] | 'choral' | 'nabcChoral' | 'aboveNote' | 'chordNote' | 'bracket'; index: number }
  | { kind: 'lyric' | 'above' | 'chord' | 'translation' | 'comment'; group: number }
  | { kind: 'control'; group: number; ordinal: number }
  | { kind: 'nabc'; group: number; segment: number; layer: number; unit: number }
  | { kind: 'title' | 'subtitle' | 'commentary' | 'mode' | 'initial' }

const fields = {
  lyric: ['group'],
  above: ['group'],
  chord: ['group'],
  translation: ['group'],
  comment: ['group'],
  control: ['group', 'ordinal'],
  nabc: ['group', 'segment', 'layer', 'unit'],
  title: [],
  subtitle: [],
  commentary: [],
  mode: [],
  initial: [],
} as Record<string, string[]>

export const eraseKey = (kind: EraseTarget['kind'], ...values: number[]) => [kind, ...values].join(':')
export function readEraseKey(key: string): EraseTarget {
  const [kind, ...values] = key.split(':')
  const names = fields[kind] ?? ['index']
  return Object.fromEntries([
    ['kind', kind],
    ...names.map((name, i) => [name, Number(values[i])]),
  ]) as EraseTarget
}

/** As marcas que começam ou terminam em outra sílaba continuam no texto. */
function openTags(lyric: string) {
  const kept: string[] = []
  for (const tag of lyric.match(/<\/?(?:b|i|c|ul|sc|e|nlba)>/g) ?? []) {
    if (kept.at(-1) === tag.replace('/', '')) kept.pop()
    else kept.push(tag)
  }
  return kept.join('')
}
function withoutLyric(source: string) {
  const { lyric, translation, above, translationEnd } = lyricAnnotations(source)
  return replaceAnnotations(openTags(lyric), translation, above, translationEnd)
}
/** Tira um neuma e o espaço que o separava do seguinte. */
function withoutUnit(source: string, unit: number) {
  const gap = /[/` ]/
  for (let i = 0, at = 0; ; i++) {
    while (gap.test(source[at] ?? '')) at++
    if (at >= source.length) return source
    const { start, end } = readUnit(source, at)
    at = end
    if (i !== unit) continue
    const after = source.slice(end).replace(/^[/` ]+/, '')
    const before = source.slice(0, start)
    return after ? before + after : before.replace(/[/` ]+$/, '')
  }
}

export type Erasure =
  | { operation: Operation }
  | { headers: string[] }
  | { note: number }
  | undefined

export function erasure(target: EraseTarget, groups: Group[]): Erasure {
  switch (target.kind) {
    case 'note':
      return { note: target.index }
    case 'choral':
    case 'nabcChoral':
      return { operation: { type: 'noteExtra', index: target.index, kind: target.kind, value: '' } }
    case 'chordNote':
      return { operation: { type: 'noteExtra', index: target.index, kind: 'chord', value: '' } }
    case 'aboveNote':
      return { operation: { type: 'noteExtra', index: target.index, kind: 'above', value: '' } }
    case 'bracket':
      return { operation: { type: 'bracket', index: target.index, kind: 'remove' } }
    case 'mora':
    case 'horizontal':
    case 'vertical':
    case 'special':
      return { operation: { type: 'eraseMark', index: target.index, kind: target.kind } }
    case 'title':
      return { headers: ['name'] }
    case 'subtitle':
      return { headers: ['office-part', 'occasion'] }
    case 'commentary':
    case 'mode':
      return { headers: [target.kind] }
    // A capitular é um estilo da primeira letra. Quem a tira é o App.
    case 'initial':
      return
  }
  const group = groups[target.group]
  if (!group) return
  const at = target.group
  switch (target.kind) {
    case 'control':
      if (!groupControls(group)[target.ordinal]) return
      return { operation: { type: 'removeSign', group: at, ordinal: target.ordinal } }
    case 'comment':
      return { operation: { type: 'comment', group: at, comments: [] } }
    case 'lyric':
      return { operation: { type: 'eraseText', group: at, lyric: withoutLyric(group.lyric) } }
    case 'above':
      return { operation: { type: 'eraseText', group: at, lyric: withAbove(group.lyric, '', group.chord?.prefix) } }
    case 'chord': {
      if (!group.chord || !group.lyric.includes(group.chord.prefix)) return
      const current = lyricAnnotations(group.lyric).above
      const rest = current.slice(group.chord.prefix.length).trimStart()
      return { operation: { type: 'eraseText', group: at, lyric: withAbove(group.lyric, rest) } }
    }
    case 'translation':
      return { operation: { type: 'eraseText', group: at, lyric: withTranslation(group.lyric, '') } }
    case 'nabc': {
      const { segment, layer, unit } = target
      const source = group.segments?.[segment]?.fields[layer]
      if (source === undefined) return
      const updates = [{ segment, layer, value: withoutUnit(source, unit) }]
      return { operation: { type: 'nabc', group: at, updates } }
    }
  }
}
