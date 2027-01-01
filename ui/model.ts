import type { Clean } from './clean'
import { annotationText, lyricAnnotations } from './annotations'
import { barLabels, extraBars, pitchedLabels } from './summary'
export type Format = 'gabc' | 'gly' | 'notker'
/** O GLY fica fora da versão inicial. Veja GLY_SUPPORT em src-tauri/src/files.rs. */
export const glySupport: boolean = false
export type Liquescence = 'Deminutus' | 'AuctusAscending' | 'AuctusDescending'
export type Orientation = 'Ascending' | 'Descending' | 'Upright'
export type Chord = { text: string; prefix: string; rubric: string; voicing?: number[] }
export type Note = {
  chord?: Chord
  kind: 'note'
  index: number
  glyph: {
    kind: string
    count: number
    newElement: boolean
    onset: 'Normal' | 'InitioDebilis' | 'Fused'
    orientation: Orientation | null
  } | null
  position: string
  orientation: Orientation | null
  onset: 'Normal' | 'Fused' | 'InitioDebilis'
  shape: string
  pitch: string | null
  semitones: number
  cavum: boolean
  linea: boolean
  overlay: boolean
  bracket: string | null
  extras?: string[]
  special: number | null
  mora: number
  dots: number[]
  episemas: string[]
  ictus: number
  horizontal: boolean
  vertical: boolean
  liquescence: Liquescence | null
}
export type Clef = { kind: 'clef'; key: 'c' | 'f'; line: number; flat: boolean }
export function validClefLine(line: number, lines: number) {
  return Number.isInteger(line) && line >= 1 && line <= Math.min(lines, 5)
}
export const clefSign = (clef: Clef) => clef.key + (clef.flat ? 'b' : '') + clef.line
export type MusicSymbol =
  | Note
  | Clef
  | { kind: 'division'; sign: string }
  | { kind: 'accidental'; sign: string; position: string }
  | { kind: 'space'; sign: string }
  | { kind: 'break'; ragged: boolean; custos: boolean | null }
  | { kind: 'custos'; pitch: string | null; suppressed: boolean }
export type NabcSegment = { first: number; count: number; fields: string[] }
export type NabcUpdate = { segment: number; layer: number; value: string }
export type Group = {
  segments?: NabcSegment[]
  layoutControls?: string[]
  nabc?: boolean
  comments: string[]
  lyric: string
  chord?: Chord
  joined: boolean
  symbols: MusicSymbol[]
}
/** Nome provisório de uma peça nova. Não é desenhado como título. */
export const untitled = 'Sem título'
export function hasChords(score: Score) {
  return score.groups.some((g) => g.chord || g.symbols.some((s) => s.kind === 'note' && s.chord))
}
export type Score = {
  comments: string[]
  title: string
  headers?: [string, string][]
  office: string
  mode: string
  lines: number
  groups: Group[]
  nabcLines?: number
  nabc: boolean
}
export const simpleShapes = {
  punctum: 'Punctum',
  virga: 'Virga',
  inclinatum: 'Inclinatum',
  quilisma: 'Quilisma',
  oriscus: 'Oriscus',
  stropha: 'Stropha',
  reversedvirga: 'ReversedVirga',
  oriscusscapus: 'OriscusScapus',
  quadratum: 'Quadratum',
  quilismaquadratum: 'QuilismaQuadratum',
  lineapunctum: 'LineaPunctum',
} as const
export type SimpleShape = keyof typeof simpleShapes
export type Insertion = {
  group: number
  anchor: number | null
  after: boolean
  position: string
  shape: Tool
  line?: number
  edge?: boolean
  /** Ordem da barra usada como referência no lugar de uma nota. */
  bar?: number
}
export type Action =
  | Tool
  | 'step'
  | 'insert'
  | 'remove'
  | 'pes'
  | 'clivis'
  | 'torculus'
  | 'porrectus'
  | 'scandicus'
  | 'climacus'
  | 'mora'
  | 'vertical'
  | 'horizontal'

export const pitchNames: Record<string, string> = {
  Do: 'Dó',
  Re: 'Ré',
  Mi: 'Mi',
  Fa: 'Fá',
  Sol: 'Sol',
  La: 'Lá',
  Si: 'Si',
}
export const positions = 'abcdefghijklmnp'
export const staffIndex = (letter: string) => positions.indexOf(letter)
export function plainText(text: string) {
  return annotationText(lyricAnnotations(text).lyric).replace(/[{}]/g, '')
}

export const controls = {
  minima: 'Mínima',
  minor: 'Menor',
  maior: 'Maior',
  finalis: 'Final',
  ...barLabels,
  ...pitchedLabels,
  cb: 'Dó com bemol',
  fb: 'Fá com bemol',
  c: 'Clave de dó',
  f: 'Clave de fá',
  break: 'Quebra esticada',
  ragged: 'Quebra sem esticar',
}
export const signs = {
  ...extraBars,
  minima: ',',
  minor: ';',
  maior: ':',
  finalis: '::',
  break: 'z',
  ragged: 'Z',
}
export const tools = { ...simpleShapes, ...controls }
export type Tool = keyof typeof tools
export type Range = { first: number; last: number }
export type Passage = 'copy' | 'paste' | 'duplicate' | 'delete' | 'cut' | 'transpose' | 'edit' | 'mark'
export type Operation =
  | { type: 'pattern'; index: number; template: string }
  | { type: 'overlay'; index: number; pitch: string | null }
  | { type: 'bracket'; index: number; kind: string; end?: number; mm?: number }
  | { type: 'nabc'; group: number; updates: NabcUpdate[] }
  | {
      type: 'insertNabc'
      group: number
      segment: number
      layer: number
      code: string
      split: number | null
    }
  | { type: 'splitNabc'; index: number }
  | { type: 'alignNabc'; group: number; left: number; count: number | null }
  | { type: 'sign'; group: number; anchor: number | null; after: boolean; sign: string }
  | { type: 'replaceSign'; group: number; ordinal: number; sign: string }
  | { type: 'replaceDivision'; group: number; ordinal: number; sign: string }
  | { type: 'removeSign'; group: number; ordinal: number }
  | {
      type: 'noteExtra'
      index: number
      kind: 'choral' | 'nabcChoral' | 'ledger' | 'space' | 'above' | 'chord'
      value: string
    }
  | { type: 'eraseMark'; index: number; kind: 'mora' | 'horizontal' | 'vertical' | 'special' }
  | { type: 'eraseText'; group: number; lyric: string }
  | { type: 'clean'; options: Clean }
  | { type: 'comment'; group: number; comments: string[] }
  | { type: 'split'; group: number; index: number; left: string; right: string }
  | { type: 'join'; group: number }
  | { type: 'replace'; index: number; count: number; figure: { type: Action } }
  | { type: 'boundary' | 'mark'; index: number; sign: string }
export type ContextTarget = {
  group: number
  index?: number
  x: number
  y: number
  ordinal?: number
  nabc?: { segment: number; layer: number; unit?: number }
  /** O elemento sob o ponteiro, quando não é uma nota. */
  key?: string
  /** Clique duplo: abre o editor direto, sem o menu. */
  direct?: boolean
}

/** Sinais do grupo na ordem usada pelo Rust para localizá-los. */
export const groupControls = (group: Group) =>
  group.symbols.filter((s) =>
    ['clef', 'break', 'division', 'accidental', 'custos'].includes(s.kind),
  )
