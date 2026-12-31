// Seleção de elementos da folha: notas, neumas NABC, letra, barras, textos e cabeçalhos.
// Cada elemento tem a mesma chave que a borracha usa, em `data-erase`.
import { eraseKey, erasure, readEraseKey, type EraseTarget } from './eraser'
import type { Group, Operation } from './model'

export type PickMode = 'set' | 'add' | 'toggle'
export type Box = { left: number; top: number; right: number; bottom: number }
export type Frame = { key: string; box: Box }

export const noteKey = (index: number) => eraseKey('note', index)
/** Sinais desenhados junto da nota, que somem com ela. */
const attached = ['mora', 'horizontal', 'vertical', 'special']

export function pickedNotes(keys: string[]) {
  return keys
    .map(readEraseKey)
    .flatMap((target) => (target.kind === 'note' ? [target.index] : []))
    .sort((a, b) => a - b)
}
export const consecutive = (notes: number[]) =>
  notes.length > 0 && notes[notes.length - 1] - notes[0] === notes.length - 1

/** Tira os sinais cuja nota também está na seleção. A nota já os leva consigo. */
export function withoutAttached(keys: string[], always = false) {
  return keys.filter((key) => {
    const target = readEraseKey(key)
    if (!attached.includes(target.kind) || !('index' in target)) return true
    return !always && !keys.includes(noteKey(target.index))
  })
}

export function groupOf(target: EraseTarget, groups: Group[]) {
  if ('group' in target) return target.group
  if (!('index' in target)) return
  const at = groups.findIndex((g) =>
    g.symbols.some((s) => s.kind === 'note' && s.index === target.index),
  )
  return at < 0 ? undefined : at
}

/**
 * Shift + clique. Entre dois elementos do mesmo tipo, vale o que há desse tipo entre eles. Entre
 * tipos diferentes, vale o que há dos dois tipos nas sílabas do intervalo. `keys` segue a ordem
 * da partitura.
 */
export function between(keys: string[], from: string, to: string, groups: Group[]) {
  const sort = (key: string) => {
    const target = readEraseKey(key)
    return target.kind === 'nabc' ? 'nabc' + target.layer : target.kind
  }
  const all = [...new Set(keys)]
  const kinds = [sort(from), sort(to)]
  const same = all.filter((key) => kinds.includes(sort(key)))
  if (kinds[0] === kinds[1]) {
    const ends = [same.indexOf(from), same.indexOf(to)].sort((a, b) => a - b)
    return ends[0] < 0 ? [from, to] : same.slice(ends[0], ends[1] + 1)
  }
  const place = (key: string) => groupOf(readEraseKey(key), groups)
  const a = place(from)
  const b = place(to)
  if (a === undefined || b === undefined) return [from, to]
  return same.filter((key) => {
    const group = place(key)
    return group !== undefined && group >= Math.min(a, b) && group <= Math.max(a, b)
  })
}

/** O que apagar, do fim para o começo: um grupo que fica vazio sai da peça. */
export function eraseAll(keys: string[], groups: Group[]) {
  const order = ['nabc', 'comment', 'above', 'chord', 'aboveNote', 'chordNote', 'translation', 'lyric', 'control']
  const notes = pickedNotes(keys)
  const headers = new Set<string>()
  const operations: Operation[] = []
  const draft = groups.map((group) => ({ ...group }))
  const rank = (target: EraseTarget) => [
    'group' in target ? target.group : Infinity,
    -order.indexOf(target.kind),
    target.kind === 'control' ? target.ordinal : 0,
    target.kind === 'nabc' ? target.unit : 0,
  ]
  const targets = withoutAttached(keys)
    .map(readEraseKey)
    .sort((a, b) => {
      const [x, y] = [rank(a), rank(b)]
      const i = x.findIndex((value, at) => value !== y[at])
      return i < 0 ? 0 : y[i] - x[i]
    })
  for (const target of targets) {
    const found = erasure(target, draft)
    if (!found || 'note' in found) continue
    if ('headers' in found) {
      for (const name of found.headers) headers.add(name)
      continue
    }
    const { operation } = found
    operations.push(operation)
    // O próximo elemento da mesma sílaba parte do texto que já perdeu este.
    if (operation.type === 'eraseText') draft[operation.group].lyric = operation.lyric
    if (operation.type === 'nabc') {
      const group = draft[operation.group]
      group.segments = group.segments?.map((segment, at) => ({
        ...segment,
        fields: segment.fields.map(
          (field, layer) =>
            operation.updates.find((u) => u.segment === at && u.layer === layer)?.value ?? field,
        ),
      }))
    }
  }
  return { operations, notes, headers: [...headers] }
}

/** Onde cada elemento está desenhado, nas medidas da folha. */
export function frames(svg: SVGSVGElement, only?: Set<string>): Frame[] {
  const matrix = svg.getScreenCTM()?.inverse()
  if (!matrix) return []
  const found: Frame[] = []
  for (const node of svg.querySelectorAll('[data-erase]')) {
    const key = node.getAttribute('data-erase')
    if (!key || (only && !only.has(key))) continue
    // O neuma tem um retângulo próprio. A caixa da letra de cada sinal é bem maior que a tinta.
    if (key.startsWith('nabc:') && node.tagName !== 'rect') continue
    // O modo e a capitular também têm uma área de clique própria, por cima do texto.
    if ((key === 'mode' || key === 'initial') && node.tagName === 'text') continue
    const shape = node.querySelector('.hit, .bar-hit, .sign-hit') ?? node
    const { left, top, right, bottom } = shape.getBoundingClientRect()
    if (right <= left && bottom <= top) continue
    const a = new DOMPoint(left, top).matrixTransform(matrix)
    const b = new DOMPoint(right, bottom).matrixTransform(matrix)
    found.push({ key, box: { left: a.x, top: a.y, right: b.x, bottom: b.y } })
  }
  return found
}
