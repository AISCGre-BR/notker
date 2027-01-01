import { choralSign, fixedLedger, nabcChoral } from './noteExtras'
import { annotationText, lyricAnnotations } from './annotations'
import { pointsPerMm, readInk, stripInk } from './ink'
import { lyricRuns, lyricScale, type LyricRun, type Tag } from './markup'
import { brackets, type Bracket } from './brackets'
import {
  alignment,
  shapeNabc,
  otherTradition,
  tradition,
  nabcFonts,
  nabcPlacement,
  insertionPlacement,
  type NabcTool,
  type NabcPlacement,
  type Tradition,
  type NabcRun,
} from './nabc'
import { placeSigns, type Signs } from './signs'
import { clefFlatOffset, clefWidth, compound, lineGap, noteWidth, repeatStep } from './greciliae'
import { defaults, type Engraving } from './engraving'
import {
  plainText,
  staffIndex,
  untitled,
  type Clef,
  type Group,
  type MusicSymbol,
  type Note,
  type Orientation,
  type Score,
} from './model'

export const paperWidth = 920
export const textFamily = (name: string, print = false) =>
  '"' + name + '", ' + (print ? 'Junicode, ' : '') + '"Liberation Serif", serif'
export { lineGap }
export const staffY = (line: number, count: number) => (count - line) * lineGap
export const noteY = (position: string, lines: number) =>
  ((2 * lines + 1 - staffIndex(position)) * lineGap) / 2

type Glyph = Signs & {
  custos?: number
  join?: number
  hollow?: boolean
  compound?: string
  stacked?: boolean
  orientation?: Orientation
  inkOffset?: number
  inkRise?: number
}
type Column = {
  runs: Transcription[]
  comments: string[]
  index: number
  x: number
  musicLeft: number
  musicRight: number
  textLeft: number
  textRight: number
  bar: boolean
  shrink: number
  hyphen?: number
  lyric: string
  /** Tamanho e cor da letra. A cor só vem quando a sílaba tem uma própria. */
  size: number
  color?: string
  translation: string
  translationSize: number
  translationColor?: string
  translationX: number
  /** Textos acima da pauta, alinhados pela esquerda como no GregorioTeX. */
  above: { text: string; x: number; size: number; color?: string; note?: number; chord?: boolean }[]
  /** Onde termina o mais longo deles. */
  aboveRight: number
  aboveY: number
  translationY: number
  formatted?: LyricRun[]
  tied?: { run: LyricRun; x: number; paths: string[]; strokeWidth: number }[]
  rubric: string
  joined: boolean
  clear: boolean
  glyphs: Glyph[]
}
type System = {
  clefComments: string[]
  left: number
  right: number
  y: number
  nabcY?: number
  ascent: number
  arcs: Bracket[]
  below: number
  lyricY: number
  stretch: number
  clef: Clef
  clefGroup?: number
  columns: Column[]
  custos?: number
  endClef: Clef
  forced?: Extract<MusicSymbol, { kind: 'break' }>
}

// A identidade da geometria não é a identidade dos símbolos editáveis.
// Uma pauta reaproveitada recebe símbolos da revisão atual, mas pode manter
// os VNodes se também conservar os custos e comentários finais.
const visualRows = new WeakMap<System, object>()
export function rowVisualKey(row: System) {
  let key = visualRows.get(row)
  if (!key) visualRows.set(row, key = {})
  return key
}

// Cache privado de uma folha: somente a revisão anterior. As coordenadas
// internas das colunas não dependem da posição da pauta na página.
type Geometry = { column: Column; ordinals: number[] }
type Checkpoint = {
  index: number
  row: number
  tags: Tag[]
  clef: Clef
  arcs: ReturnType<ReturnType<typeof brackets>['state']>
  initial: string
  initialIndex: number
  initialWidth: number
}
type CachedLayout = {
  signature: string
  score: Score
  keys: string[]
  protectedAfter: Set<number>
  geometry: (Map<string, Geometry> | undefined)[]
  checkpoints: Checkpoint[]
  rows: System[]
}
export function createLayoutCache() {
  return {
    previous: undefined as CachedLayout | undefined,
    stats: { groupsComputed: 0, groupsReused: 0, groupsVisited: 0, systemsComputed: 0, prefixReused: 0, suffixReused: 0 },
  }
}
type LayoutCache = ReturnType<typeof createLayoutCache>

// Também invalida o cache quando uma fonte já carregada é adicionada ao
// FontFaceSet (fontes do sistema), sem depender apenas de loadingdone.
const fontIds = new WeakMap<FontFace, number>()
let nextFont = 0
function fontSignature() {
  return Array.from(document.fonts ?? [], face => {
    if (!fontIds.has(face)) fontIds.set(face, ++nextFont)
    return [fontIds.get(face), face.status]
  })
}

function geometryCopy(col: Column, symbol: (g: Glyph, i: number) => MusicSymbol): Column {
  return {
    ...col,
    comments: [...col.comments],
    above: col.above.map(a => ({ ...a })),
    runs: col.runs.map(r => ({ ...r })),
    glyphs: col.glyphs.map((g, i) => ({ ...g, symbol: symbol(g, i) })),
  }
}

// Meça em milésimos de em para evitar arredondar cada letra na resolução da tela.
const measure = document.createElement('canvas').getContext('2d')!
// Cada distribuição começa com as fontes disponíveis naquele instante.
// Sílabas e sinais repetidos reutilizam a medida em milésimos de em.
let widths: Map<string, number> | undefined
export function textWidth(text: string, size: number, family: string) {
  if (!text) return 0
  const key = family + '\0' + text
  let width = widths?.get(key)
  if (width === undefined) {
    measure.font = '1000px ' + textFamily(family)
    width = measure.measureText(text).width
    widths?.set(key, width)
  }
  return (width * size) / 1000
}

const specialLyric = (runs: LyricRun[]) => runs.some(r => r.elision || r.tie)
function runWidth(run: LyricRun, size: number, family: string) {
  const em = size * lyricScale(run)
  return run.tie ? em * (run.tie === 'tilde' ? 0.7 : 0.2) : textWidth(run.text, em, family)
}
function lyricGeometry(text: string, source: string, runs: LyricRun[], size: number, style: Engraving) {
  const formatted = specialLyric(runs)
  const rangeWidth = (from: number, to: number) => {
    if (!formatted) return textWidth(text.slice(from, to), size, style.textFont)
    let at = 0
    let width = 0
    for (const run of runs) {
      const end = at + run.text.length
      const a = Math.max(from, at), b = Math.min(to, end)
      if (a < b) width += run.tie ? runWidth(run, size, style.textFont)
        : textWidth(text.slice(a, b), size * lyricScale(run), style.textFont)
      at = end
    }
    return width
  }
  const width = rangeWidth(0, text.length)
  let center = width / 2
  if (style.centering === 'firstletter') {
    center = rangeWidth(0, (Array.from(text)[0] ?? '').length) / 2
  } else if (style.centering === 'vowel') {
    const display = (raw: string) => formatted
      ? lyricRuns(raw, new Set()).map(r => r.text).join('')
      : plainText(raw)
    const explicit = source.match(/{([^{}]+)}/)
    const marked = explicit && display(explicit[1])
    const prefix = explicit && display(source.slice(0, explicit.index))
    const offset = prefix
      ? Math.max(0, prefix.length - (display(source).length - text.length))
      : 0
    // As vogais elididas ocupam espaço, mas não definem o centro cantado.
    const positions: number[] = []
    let masked = ''
    if (formatted) {
      let at = 0
      for (const run of runs)
        for (let i = 0; i < run.text.length; i++, at++) {
          if (run.elision || !run.tie || run.tie === 'auto') {
            positions.push(at)
            masked += run.elision ? '\uFFFE' : run.text[i]
          }
        }
    } else {
      masked = text
    }
    const vowels = /[aeiouyæœáéíóúýǽàèìòùâêîôûãõäëïöü]+/iu
    const match = vowels.exec(masked)
    let start = match?.index ?? 0
    let vowel = match?.[0] ?? ''
    if (marked && text.startsWith(marked, offset)) {
      vowel = marked
      start = offset
    } else {
      while (vowel.length > 1 && /^[iu]/i.test(vowel)) {
        vowel = vowel.slice(1)
        start++
      }
      // Uma elisão depois de qu, gu ou y não força o centro no prefixo.
      const end = start + vowel.length
      if (formatted && vowel.length === 1 && masked[end] === '\uFFFE' &&
          (/^y$/i.test(vowel) || /^(qu|gu)$/i.test(masked.slice(start - 1, end)))) {
        const next = vowels.exec(masked.slice(end))
        start = end + (next?.index ?? 0)
        vowel = next?.[0] ?? ''
      }
    }
    if (vowel) {
      const forced = marked && text.startsWith(marked, offset)
      const a = forced ? start : positions[start] ?? start
      const b = forced ? start + vowel.length : (positions[start + vowel.length - 1] ?? (start + vowel.length - 1)) + 1
      center = rangeWidth(0, a) + rangeWidth(a, b) / 2
    }
  }
  // As ligaduras têm avanço de 0,2 em, mas o traço cobre 0,7 em,
  // entrando no espaço das letras vizinhas (Gregorio 6.2).
  let x = -center
  const tied = runs.some(r => r.tie) ? runs.map(run => {
    const em = size * lyricScale(run)
    const tie = run.tie === 'auto' ? style.lyricTie : run.tie
    const paths: string[] = []
    if (tie === 'tilde') {
      const base = -0.32 * em
      paths.push(`M${x + 0.05 * em} ${base} C${x + 0.2 * em} ${base - 0.24 * em} ${x + 0.5 * em} ${base + 0.24 * em} ${x + 0.65 * em} ${base}`)
    } else if (tie) {
      const left = x - 0.25 * em, right = x + 0.45 * em
      for (const [enabled, level, depth] of [
        [tie !== 'overtie', 0.12, 0.24],
        [tie !== 'undertie', -0.68, -0.24],
      ] as const) {
        if (!enabled) continue
        const base = level * em, control = base + depth * em
        paths.push(`M${left} ${base} C${left + 0.15 * em} ${control} ${right - 0.15 * em} ${control} ${right} ${base}`)
      }
    }
    const result = { run, x, paths, strokeWidth: 0.03 * em }
    x += runWidth(run, size, style.textFont)
    return result
  }) : undefined
  return { center, width, tied }
}

function spaceWidth(sign: string, space: number) {
  const raw = sign.replace(/^!/, '')
  if (!raw) return 0
  if (raw === '/0' || raw === '/!') return space / 2
  const custom = /^\/\[(-?(?:\d+(?:\.\d*)?|\.\d+))\]$/.exec(raw)
  if (custom) return space * 3 * Math.max(-10, Math.min(10, Number(custom[1])))
  // Mantenha a métrica histórica dos espaços simples; o fator usa o espaço grande.
  return raw === '//' ? space * 2 : space
}

// Um único caractere de fonte mantém um alvo de edição por nota.
function placeCompound(
  symbols: MusicSymbol[],
  [space, next]: MusicSymbol[],
  cursor: number,
  lines: number,
) {
  if (!symbols.every((s): s is Note => s.kind === 'note')) return
  const figure = compound(symbols)
  if (!figure || figure.centers.length !== symbols.length) return
  const { centers, text, fused } = figure
  const height = (note: Note) => noteY(note.position, lines)
  const parts = symbols.map((symbol, i) => ({
    symbol,
    x: cursor + centers[i],
    y: height(symbol),
    compound: i === 0 ? text : '',
    inkOffset: centers[0],
    inkRise: fused ? height(symbols[1]) - height(symbols[0]) : 0,
    stacked: centers[i] === centers[i - 1] || centers[i] === centers[i + 1],
  }))
  let width = figure.width + (symbols[symbols.length - 1].mora ? noteWidth : 0)
  // Em g.h!iwj, a nota seguinte sobe o bastante para o ponto do pes ficar
  // embaixo dela.
  const reach =
    symbols[0].glyph?.kind === 'Podatus' &&
    space?.kind === 'space' &&
    space.sign === '!' &&
    next?.kind === 'note'
      ? height(next)
      : Infinity
  // O ponto de uma nota interna também precisa caber.
  for (const [i, note] of symbols.slice(0, -1).entries())
    if (note.mora && reach > height(note) - lineGap)
      width = Math.max(width, centers[i] + noteWidth * 1.5)
  return { parts, width }
}

function arrangeMusic(symbols: MusicSymbol[], lines: number, style: Engraving) {
  const space = ((lineGap / 4) * style.neumeGap) / 100
  const glyphs: Glyph[] = []
  let cursor = 0
  let previous: Glyph | undefined
  let orientation: Orientation | undefined
  for (let i = 0; i < symbols.length; i++) {
    const symbol = symbols[i]
    if (
      symbol.kind === 'break' ||
      (symbol.kind === 'custos' && (symbol.suppressed || (!symbol.pitch && !style.custos))) ||
      (symbol.kind === 'clef' && !style.clef)
    )
      continue
    if (symbol.kind === 'space') {
      cursor += spaceWidth(symbol.sign, space)
      previous = undefined
      continue
    }
    if (symbol.kind === 'note' && symbol.glyph) {
      const { count, newElement } = symbol.glyph
      const fused = symbol.glyph.onset === 'Fused' && !newElement
      if (!fused) {
        if (previous) cursor += newElement ? space : (space * 3) / 4
        previous = undefined
      }
      orientation = symbol.glyph.orientation ?? undefined
      const figure =
        count > 1
          ? placeCompound(
              symbols.slice(i, i + count),
              symbols.slice(i + count, i + count + 2),
              cursor,
              lines,
            )
          : undefined
      if (figure) {
        const first: Glyph = figure.parts[0]
        if (previous && previous.y !== first.y) first.join = previous.y - first.y
        glyphs.push(...figure.parts)
        previous = figure.parts.at(-1)
        cursor += figure.width
        i += count - 1
        continue
      }
    }
    const y = 'position' in symbol ? noteY(symbol.position, lines) : 0
    let width = noteWidth
    if (symbol.kind === 'clef') width = clefWidth(symbol.key) + lineGap
    if (symbol.kind === 'division')
      width = ['::', '`', ',?'].includes(symbol.sign) ? noteWidth : lineGap / 16
    if (symbol.kind === 'note' && (symbol.linea || symbol.shape === 'LineaPunctum'))
      width = (noteWidth * 266) / 166
    if (symbol.kind === 'accidental') width = noteWidth + space
    if (symbol.kind === 'note' && symbol.shape === 'Inclinatum') width = (lineGap * 3) / 5
    // Dentro da sílaba, a barra precisa de respiro próprio dos dois lados.
    // Sozinha no grupo, o espaço vem de `advance`.
    const air = symbol.kind === 'division' ? (lineGap * style.barGap) / 300 : 0
    if (air && glyphs.length) cursor += air
    const glyph: Glyph = { symbol, x: cursor + width / 2, y }
    if (air && symbols.slice(i + 1).some((s) => s.kind === 'note')) width += air
    if (symbol.kind === 'note') {
      glyph.orientation = orientation
      if (previous && previous.y !== y && symbol.shape !== 'Inclinatum') {
        glyph.join = previous.y - y
      }
      if (/^(Bi|Di)/.test(symbol.shape)) width += repeatStep
      if (symbol.shape.startsWith('Tri')) width += 2 * repeatStep
      if (symbol.mora) width += noteWidth
    }
    glyphs.push(glyph)
    previous = symbol.kind === 'note' ? glyph : undefined
    if (symbol.kind === 'note' && symbol.overlay) previous = undefined
    else cursor += width
  }
  // Um cavum esvazia o glifo inteiro, como no Gregorio.
  for (const [i, { symbol }] of glyphs.entries()) {
    if (symbol.kind !== 'note' || !symbol.glyph) continue
    const whole = glyphs.slice(i, i + symbol.glyph.count)
    if (whole.some((g) => g.symbol.kind === 'note' && g.symbol.cavum))
      for (const glyph of whole) glyph.hollow = true
  }
  // A primeira nota ancora o núcleo da sílaba. Pares usam o centro do glifo.
  const first = glyphs.findIndex((g) => g.symbol.kind === 'note')
  const head = glyphs[first]
  const pair = head?.symbol.kind === 'note' && head.symbol.glyph?.count === 2 && glyphs[first + 1]
  const musicLeft = pair ? (head.x + pair.x) / 2 : (head?.x ?? cursor / 2)
  for (const glyph of glyphs) glyph.x -= musicLeft
  return { glyphs, musicLeft, musicRight: cursor - musicLeft }
}

export type Transcription = {
  segment: number
  layer: number
  font: Tradition
  size: number
  source: string
  x: number
  y: number
  run: NabcRun
  first?: number
}

/** As colunas não conhecem a peça: leve junto a tradição do primeiro campo. */
type Placement = NabcPlacement & { first: Tradition }

// A posição vem das notas do segmento, mesmo quando várias transcrições
// ocupam a mesma sílaba. Desloque o segmento inteiro se os sinais se tocam.
function alignNabc(group: Group, glyphs: Glyph[], style: Engraving, placement: Placement) {
  const runs: Transcription[] = []
  const size = (lineGap * style.nabcSize) / 100
  const ends = [-Infinity, -Infinity]
  let extra = 0
  if (group.nabc) {
    const notes = glyphs.filter((g) => g.symbol.kind === 'note')
    let offset = 0
    for (const [segment, s] of (group.segments ?? []).entries()) {
      const first = notes[offset],
        last = notes[offset + s.count - 1]
      const center = s.count && first && last ? (first.x + last.x) / 2 : (first?.x ?? last?.x ?? 0)
      const current: Transcription[] = []
      let shift = 0
      for (const [layer, source] of s.fields.slice(0, 2).entries()) {
        const font = layer === 0 ? placement.first : otherTradition(placement.first)
        if (!source.trim() || (font !== placement.above && font !== placement.below)) continue
        const run = shapeNabc(source, font, size)
        const x = center - (alignment(style, font) === 'neume' ? run.bodyCenter : run.center)
        shift = Math.max(shift, ends[layer] + size * 0.15 - x - run.left)
        current.push({
          segment,
          layer,
          font,
          source,
          size,
          x,
          y: 0,
          run,
          first: s.count ? s.first : undefined,
        })
      }
      if (shift && first) {
        for (let j = glyphs.indexOf(first); j < glyphs.length; j++) glyphs[j].x += shift
        extra += shift
      }
      for (const item of current) {
        item.x += shift
        ends[item.layer] = item.x + item.run.right
        runs.push(item)
      }
      offset += s.count
    }
  }
  placeSigns(glyphs)
  return { runs, extra }
}

function band(
  columns: Column[],
  font: Tradition | undefined,
  edge: number,
  above: boolean,
  preview?: NabcRun,
) {
  const items = font ? columns.flatMap((col) => col.runs.filter((r) => r.font === font)) : []
  const runs = items.map((item) => item.run)
  if (preview) runs.push(preview)
  if (!runs.length) return { height: 0 }
  const top = Math.min(...runs.map((r) => r.top)),
    bottom = Math.max(...runs.map((r) => r.bottom))
  const gap = lineGap * 0.35
  const y = above ? edge - gap - bottom : edge + gap - top
  for (const item of items) item.y = y
  return { height: bottom - top + gap, y }
}

function column(
  index: number,
  group: Group,
  lyric: string,
  lines: number,
  size: number,
  style: Engraving,
  placement: Placement,
  formatted: LyricRun[],
): Column {
  const {
    glyphs,
    musicLeft: originalLeft,
    musicRight: originalRight,
  } = arrangeMusic(group.symbols, lines, style)
  const { runs, extra } = alignNabc(group, glyphs, style, placement)
  const annotations = lyricAnnotations(group.lyric)
  const point = (74 * lineGap * 100) / style.scale / 210 / pointsPerMm
  const inked = (source: string, usual: number) => {
    const { color, points } = readInk(source)
    return { color, size: points ? points * point : usual }
  }
  const ink = inked(annotations.lyric, size)
  const usualAbove = (size * 0.85 * style.aboveSize) / 100
  const above: Column['above'] = []
  const chordSize = (size * 0.85 * style.chordSize) / 100
  let edge = -Infinity
  function annotate(x: number, chord: Group['chord'], source: string, note?: number) {
    x = Math.max(x, edge)
    if (style.chords && chord) {
      above.push({ text: chord.text, x, size: chordSize, color: style.chordColor, chord: true, note })
      x += textWidth(chord.text, chordSize, 'TeX Gyre Pagella') + chordSize * 0.45
      edge = x
    }
    const rubric = chord?.rubric ?? source
    if (rubric) {
      const text = annotationText(rubric)
      const ink = inked(rubric, usualAbove)
      above.push({ text, x, ...ink, note })
      edge = x + textWidth(text, ink.size, style.aboveFont) + ink.size * 0.45
    }
  }
  annotate(-originalLeft, group.chord, annotations.above)
  for (const g of glyphs) {
    if (g.symbol.kind !== 'note') continue
    for (const extra of g.symbol.extras ?? [])
      if (extra.startsWith('[alt:'))
        annotate(g.x - noteWidth / 2, g.symbol.chord, extra.slice(5, -1), g.symbol.index)
  }
  const translation = annotationText(annotations.translation)
  const translated = inked(annotations.translation, size * 0.8)
  const annotationWidth = textWidth(translation, translated.size, style.textFont) / 2
  let musicLeft = Math.max(originalLeft, annotationWidth, ...runs.map((r) => -r.x - r.run.left))
  let musicRight = Math.max(
    originalRight + extra,
    annotationWidth,
    ...runs.map((r) => r.x + r.run.right),
  )
  for (const g of glyphs) {
    if (g.symbol.kind !== 'note') continue
    const width = textWidth(choralSign(g.symbol), size * 0.65, style.textFont) / 2
    if (width) {
      musicLeft = Math.max(musicLeft, -g.x + width)
      musicRight = Math.max(musicRight, g.x + width)
    }
    const ancient = nabcChoral(g.symbol)
    if (ancient) {
      musicLeft = Math.max(musicLeft, -g.x - ancient.left)
      musicRight = Math.max(musicRight, g.x + ancient.right)
    }
    for (const ledger of fixedLedger(
      g.symbol,
      (74 * lineGap * 100) / style.scale / 210,
      (lines - 1) * lineGap,
      g.y,
    )) {
      musicLeft = Math.max(musicLeft, -g.x - ledger.x1)
      musicRight = Math.max(musicRight, g.x + ledger.x2)
    }
  }
  const { center: textLeft, width: lyricWidth, tied } = lyricGeometry(lyric, stripInk(annotations.lyric), formatted, ink.size, style)
  return {
    index,
    runs,
    comments: [...group.comments],
    glyphs,
    lyric,
    ...ink,
    above,
    // Como no GregorioTeX, o texto acima da pauta não afasta as notas.
    aboveRight: Math.max(...above.map((a) => a.x + textWidth(a.text, a.size, a.chord ? 'TeX Gyre Pagella' : style.aboveFont))),
    translation,
    translationSize: translated.size,
    translationColor: translated.color,
    aboveY: 0,
    translationY: 0,
    translationX: 0,
    rubric: lyric.match(/^(?:[*∗†]+|Ps\.)/)?.[0] ?? '',
    joined: group.joined,
    clear: /<clear\/?>/.test(group.lyric),
    x: 0,
    shrink: 0,
    musicLeft,
    musicRight,
    textLeft,
    textRight: lyricWidth - textLeft,
    tied,
    bar: glyphs.length === 1 && glyphs[0].symbol.kind === 'division',
  }
}

// Durante o arrasto, recomponha apenas a música da sílaba, mantendo as
// âncoras, as quebras de pauta e a letra nas posições originais.
export function previewGlyphs(
  col: Column,
  group: Group,
  lines: number,
  style: Engraving,
  placement: Placement,
) {
  const symbols = group.symbols.slice()
  if (symbols[0]?.kind === 'clef' && col.glyphs[0]?.symbol.kind !== 'clef') symbols.shift()
  const { glyphs } = arrangeMusic(symbols, lines, style)
  alignNabc(group, glyphs, style, placement)
  return glyphs
}

// As duas faixas compartilham a âncora, mas só disputam espaço na própria faixa.
function advance(columns: Column[], col: Column, style: Engraving) {
  const prev = columns.at(-1)!
  const bar = prev.bar || col.bar
  const word = (lineGap * style.wordGap) / 100
  const syllable = (lineGap * style.syllableGap) / 100
  const spacing = bar ? (lineGap * style.barGap) / 150 : col.joined ? (syllable * 4) / 5 : word
  const notes = prev.x + prev.musicRight + col.musicLeft
  // Uma barra sem texto pode ficar sobre a letra anterior ou seguinte.
  // Uma ou mais divisões ou melismas sem texto não anulam o limite da última letra.
  let at = columns.length - 1
  while (at >= 0 && !columns[at].lyric) at--
  const anchor = columns[at]
  const lyrics = !col.lyric || !anchor ? 0 : anchor.x + anchor.textRight + col.textLeft
  const blank = col.joined ? 0 : (word * 3) / 5
  const cleared = col.clear ? prev.x + prev.musicRight + col.textLeft + spacing : 0
  // Só dois textos acima da pauta que se cobririam afastam as sílabas.
  const said = col.above.length ? columns.filter((c) => c.above.length).at(-1) : undefined
  const texts = said ? said.x + said.aboveRight + (word * 3) / 5 - col.above[0].x : 0
  col.x = Math.max(notes + spacing, lyrics + blank, cleared, texts)
  // A justificação pode ceder parte do branco, preservando os glifos e as letras.
  const tight = Math.max(
    notes + (spacing * 5) / 6,
    cleared,
    texts + prev.shrink - (said?.shrink ?? prev.shrink),
    lyrics + (blank * 4) / 5 + prev.shrink - (anchor?.shrink ?? prev.shrink),
  )
  col.shrink = prev.shrink + Math.max(0, col.x - tight)
}

export type SheetLayout = ReturnType<typeof layout>

export type Heading = {
  role: 'title' | 'subtitle' | 'commentary'
  text: string
  /** Linha de base, a partir da margem superior. */
  y: number
  size: number
}

// Título ao centro, parte litúrgica e ocasião abaixo dele e a referência à
// direita. Cada linha encolhe se não couber na largura.
function heading(score: Score, style: Engraving, width: number) {
  const headings: Heading[] = []
  if (!style.title) return { headings, height: 0 }
  const headers = new Map(score.headers)
  let y = 0
  for (const [role, text, nominal, lead] of [
    ['title', score.title === untitled ? '' : plainText(score.title), 2, 1],
    ['subtitle', [score.office, headers.get('occasion')].filter(Boolean).join(' · '), 1.2, 1.5],
    ['commentary', headers.get('commentary') ?? '', 1, 1.5],
  ] as const) {
    if (!text) continue
    const font = style[`${role}Font`]
    const unit = (lineGap * style[`${role}Size`]) / 100
    const size = Math.min(unit * nominal, width / Math.max(1, textWidth(text, 1, font)))
    y += size * (headings.length ? lead : 1)
    headings.push({ role, text, y, size })
  }
  return { headings, height: headings.length ? y + lineGap : 0 }
}

export function layout(
  score: Score,
  style: Engraving = defaults,
  inserting = false,
  paper?: { width: number; margin: number },
  tool?: NabcTool,
  forcedBefore?: ReadonlySet<number>,
  cache?: LayoutCache,
) {
  widths = new Map()
  try {
    return distribute(score, style, inserting, paper, tool, forcedBefore, cache)
  } finally {
    widths = undefined
  }
}

function distribute(
  score: Score,
  style: Engraving,
  inserting: boolean,
  paper?: { width: number; margin: number },
  tool?: NabcTool,
  forcedBefore?: ReadonlySet<number>,
  cache?: LayoutCache,
) {
  const placement: Placement = {
    ...(tool
      ? insertionPlacement(score, style, tool.font).placement
      : nabcPlacement(nabcFonts(score, style), style)),
    first: tradition(score, style, 0),
  }
  const sample = tool
    ? shapeNabc(tool.code, tool.font, (lineGap * style.nabcSize) / 100)
    : undefined
  // Mudar o papel redistribui a música mantendo a altura física da pauta.
  const a4 = (74 * lineGap * 100) / style.scale
  const width = paper ? (a4 * paper.width) / 210 : a4
  const margin = paper ? (a4 * paper.margin) / 210 : (a4 * (20 / 210) * style.margin) / 100
  const right = width - margin
  const bottom = (score.lines - 1) * lineGap
  const textSize = (((lineGap * 5) / 4) * style.textSize) / 100
  const dash = textWidth('-', textSize, style.textFont)
  const initialLines = Number(style.initialLines)
  const initialSize =
    (((bottom + 2 * lineGap) * style.initialSize) / 100) * Math.max(1, initialLines)
  const mode =
    ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII'][Number(score.mode)] || score.mode
  const annotation =
    style.mode === 'hidden' ? '' : style.mode === 'lower' ? mode.toLowerCase() : mode
  const modeSize = (((lineGap * 5) / 4) * style.modeSize) / 100
  const { headings, height: header } = heading(score, style, right - margin)
  let y = margin + header
  let initial = ''
  let initialWidth = 0
  let initialIndex = -1
  let clef: Clef = { kind: 'clef', key: 'c', line: score.lines, flat: false }
  const systems: System[] = []
  const drawArcs = brackets(a4 / 210)
  let columns: Column[] = []
  let clefComments: string[] = []
  let startClef = clef
  let clefGroup: number | undefined

  const stats = cache && (cache.stats = { groupsComputed: 0, groupsReused: 0, groupsVisited: 0, systemsComputed: 0, prefixReused: 0, suffixReused: 0 })
  const signature = cache ? JSON.stringify([style, score.lines, score.mode, placement, inserting,
    paper, tool, [...(forcedBefore ?? [])].sort((a, b) => a - b), fontSignature()]) : ''
  const previous = cache && cache.previous?.signature === signature ? cache.previous : undefined
  // A revisão Tauri chega com novas identidades de objeto. Compare conteúdo
  // completo (incluindo os índices de edição), nunca apenas o texto ou a nota.
  const keys = cache ? score.groups.map(g => JSON.stringify(g)) : []
  const geometry = keys.map((key, i) => key === previous?.keys[i] ? previous.geometry[i] : undefined)
  const checkpoints: Checkpoint[] = []
  const reusedRows: [System, System][] = []
  function measured(index: number, group: Group, lyric: string, formatted: LyricRun[] = []) {
    if (!cache || index >= keys.length) return column(index, group, lyric, score.lines, textSize, style, placement, formatted)
    let variants = geometry[index] ?? (geometry[index] = new Map())
    // Só makeColumn retira a clave inicial; as consultas de antecipação
    // usam o grupo inteiro. A letra depende das marcas abertas e capitular.
    const key = JSON.stringify([lyric, group.symbols.length, specialLyric(formatted) ? formatted : undefined])
    let entry = variants.get(key)
    if (!entry) {
      // Copy-on-write: não duplique centenas de mapas só para ler moldes.
      if (variants === previous?.geometry[index]) variants = geometry[index] = new Map(variants)
      const col = column(index, group, lyric, score.lines, textSize, style, placement, formatted)
      const ordinals = new Map(group.symbols.map((s, i) => [s, i]))
      entry = { column: col, ordinals: col.glyphs.map(g => ordinals.get(g.symbol)!) }
      // Uma quantidade limitada de variantes por grupo, sem histórico de revisões.
      if (variants.size >= 4) variants.clear()
      variants.set(key, entry)
      stats!.groupsComputed++
    } else stats!.groupsReused++
    // flush, band e advance alteram as posições. Jamais altere o molde.
    // As referências de símbolos devem pertencer à revisão atual, inclusive
    // para a borracha, os controles de quebra e o custos explícito.
    return geometryCopy(entry.column, (_, i) => group.symbols[entry!.ordinals[i]])
  }

  function lookahead(index: number, group: Group) {
    const runs = lyricRuns(group.lyric, new Set())
    return specialLyric(runs)
      ? measured(index, group, runs.map(r => r.text).join(''), runs)
      : measured(index, group, plainText(group.lyric))
  }

  // Separação da geometria interna e da coordenada vertical absoluta.
  // Preserve inclusive a ordem das operações de ponto flutuante.
  function append(row: System) {
    y += row.ascent
    row.y = y
    systems.push(row)
    y += row.lyricY + row.below + (((lineGap * 3) / 4 + textSize / 4) * style.systemGap) / 100
  }

  function left() {
    return margin + (systems.length < Math.max(1, initialLines) ? initialWidth : 0)
  }
  function start() {
    const key = style.clef ? clefWidth(startClef.key) + (startClef.flat ? lineGap : 0) : 0
    return left() + key + (lineGap * 3) / 4
  }

  function flush(last: boolean, continued = false, forced?: System['forced']) {
    if (!columns.length) return
    if (stats) stats.systemsComputed++
    const end = columns.at(-1)!
    const limit = right - (!last && (forced?.custos ?? style.custos) ? lineGap : 0)
    // Uma sílaba longa pode avançar sob a barra final.
    const extent = (shrink: number) =>
      columns.reduce((edge, col) => {
        const hyphen = continued && col === end ? dash : 0
        return Math.max(
          edge,
          col.x - col.shrink * shrink + Math.max(col.musicRight, col.textRight + hyphen),
        )
      }, 0)
    const used = extent(0)
    const slack = limit - used
    const justify = !forced?.ragged && (!last || style.lastLine === 'justify')
    const extra = justify && columns.length > 1 ? Math.max(0, slack) / (columns.length - 1) : 0
    // Só comprima se um grupo indivisível sozinho ultrapassar a largura disponível.
    const shrink = end.shrink ? Math.min(1, Math.max(0, -slack) / end.shrink) : 0
    const origin = start()
    // Uma capitular ou margem exagerada pode não deixar lugar para a música.
    const room = Math.max(lineGap, limit - origin)
    const stretch = Math.min(1, room / Math.max(1, extent(shrink) - origin))
    let high = 0
    let low = bottom
    const reserveFlat = (clef: Clef) => {
      if (!style.clef || !clef.flat) return
      const y = staffY(clef.line, score.lines) + clefFlatOffset(clef)
      high = Math.min(high, y - lineGap / 2)
      low = Math.max(low, y + lineGap / 2)
    }
    reserveFlat(startClef)
    for (const [i, col] of columns.entries()) {
      col.x = (col.x - origin + i * extra - col.shrink * shrink) * stretch + origin
      for (const g of col.glyphs) {
        if (g.symbol.kind === 'clef') reserveFlat(g.symbol)
        if (g.symbol.kind !== 'note') continue
        if (choralSign(g.symbol))
          high = Math.min(high, Math.min(g.y - lineGap * 0.85, -lineGap * 0.2) - lineGap * 0.6)
        const ancient = nabcChoral(g.symbol)
        if (ancient)
          high = Math.min(
            high,
            Math.min(g.y - lineGap * 0.85, -lineGap * 0.2) -
              (choralSign(g.symbol) ? lineGap * 0.75 : 0) -
              ancient.bottom +
              ancient.top,
          )
        for (const ledger of fixedLedger(g.symbol, a4 / 210, bottom, g.y)) {
          high = Math.min(high, g.y + ledger.y - lineGap / 4)
          low = Math.max(low, g.y + ledger.y + lineGap / 4)
        }
        if (g.symbol.special) high = Math.min(high, Math.min(g.y, 0) - lineGap * 1.3)
        high = Math.min(high, g.y - (g.symbol.horizontal ? (lineGap * 3) / 4 : (lineGap * 3) / 8))
        low = Math.max(low, g.y + (g.symbol.vertical ? lineGap : lineGap / 2))
      }
    }
    // Um texto que passaria da margem recua até caber ou até encostar no anterior.
    let edge = left()
    for (const col of columns)
      for (const a of col.above) {
        const width = textWidth(a.text, a.size, a.chord ? 'TeX Gyre Pagella' : style.aboveFont) * stretch
        const over = col.x + a.x * stretch + width - right
        if (over > 0) a.x -= Math.max(0, Math.min(over, col.x + a.x * stretch - edge)) / stretch
        edge = col.x + a.x * stretch + width
      }
    // O hífen fica junto do texto, mesmo quando um melisma continua sem letra.
    let prev: Column | undefined
    for (const col of columns) {
      if (col.bar || (!col.lyric && col.index !== initialIndex)) continue
      if (col.joined && prev) {
        const gap = (col.x - prev.x) / stretch - col.textLeft - prev.textRight
        if (gap >= (dash * style.hyphenThreshold) / 150)
          prev.hyphen = prev.textRight + Math.min((dash * 3) / 4, gap / 2)
      }
      prev = col
    }
    if (continued && prev) prev.hyphen = prev.textRight + dash / 2
    // Na primeira pauta, reserve somente a altura acima da linha superior
    // usada pela clave ou pelas notas. Entre pautas, mantenha o ritmo vertical.
    const topClef = style.clef && startClef.line === score.lines
    let clearance = Math.max((lineGap * (systems.length || topClef ? 7 : 1)) / 8, -high)
    const arcs = drawArcs(
      columns.flatMap((c) =>
        c.glyphs.flatMap((g) =>
          g.symbol.kind === 'note' && g.symbol.bracket
            ? [{ code: g.symbol.bracket, x: c.x + g.x * stretch, note: g.symbol.index }]
            : [],
        ),
      ),
      start(),
      right,
      -Math.max(-high, lineGap * 0.55),
    )
    if (arcs.length) clearance += lineGap * (arcs.some((a) => a.kind === 'ocba') ? 1.5 : 0.9)
    const upper = band(
      columns,
      placement.above,
      -clearance,
      true,
      tool?.font === placement.above ? sample : undefined,
    )
    let ascent = clearance + upper.height
    if (columns.some((c) => c.above.length)) {
      for (const col of columns) col.aboveY = -ascent - textSize * 0.3
      ascent += (Math.max(...columns.flatMap((c) => c.above.map((a) => a.size))) * 1.2) / 0.85
    }
    // Uma sílaba maior que as outras afasta a letra da pauta inteira.
    const tall = Math.max(textSize, ...columns.map((c) => (c.lyric ? c.size : 0)))
    // A faixa inferior fica entre a pauta e a letra, que desce para dar lugar a ela.
    const lower = band(
      columns,
      placement.below,
      low,
      false,
      tool?.font === placement.below ? sample : undefined,
    )
    const upperTie = columns.some(c => c.tied?.some(p => {
      const tie = p.run.tie === 'auto' ? style.lyricTie : p.run.tie
      return tie === 'overtie' || tie === 'doubletie'
    }))
    const lyricY =
      lower.height +
      Math.max(
        bottom + (((textSize * 3) / 2) * style.textGap) / 100 + (tall - textSize) * 0.7,
        low + tall * (lower.height || upperTie ? 0.9 : 2 / 3),
      )
    let below = 0
    if (columns.some((c) => c.translation)) {
      let translationStart: Column | undefined
      const grown =
        Math.max(0, ...columns.map((c) => (c.translation ? c.translationSize : 0)) , textSize * 0.8) -
        textSize * 0.8 +
        (tall - textSize) * 0.3
      for (const col of columns) {
        col.translationY = lyricY + below + textSize * 1.15 + grown
        if (col.translation) translationStart = col
        if (
          lyricAnnotations(score.groups[col.index]?.lyric ?? '').translationEnd &&
          translationStart
        ) {
          translationStart.translationX = (col.x - translationStart.x) / (2 * stretch)
          translationStart = undefined
        }
      }
      below += textSize * 1.3 + grown * 1.3
    }
    const short = last && style.lastLine === 'short'
    append({
      nabcY: tool ? (tool.font === placement.above ? upper.y : lower.y) : undefined,
      arcs,
      clefComments,
      left: left(),
      right: short ? Math.min(right, used) : right,
      y: 0,
      ascent,
      below,
      lyricY,
      stretch,
      columns,
      clef: startClef,
      endClef: clef,
      forced,
      clefGroup,
    })
    clefComments = []
    columns = []
    startClef = clef
    clefGroup = undefined
  }

  // A área <nlba> bloqueia quebras automáticas internas. Uma quebra explícita
  // continua tendo precedência. Se ela for larga demais, o sistema é comprimido.
  const protectedAfter = new Set<number>()
  let noBreak = false
  let translationStartIndex: number | undefined
  for (const [i, group] of score.groups.entries()) {
    const markers = [...(group.lyric.match(/<\/?nlba>/g) ?? []), ...(group.layoutControls ?? [])]
    for (const marker of markers) noBreak = marker === '<nlba>'
    const ann = lyricAnnotations(group.lyric)
    if (ann.translation) translationStartIndex = i
    if (ann.translationEnd && translationStartIndex !== undefined) {
      for (let j = translationStartIndex; j < i; j++) protectedAfter.add(j)
      translationStartIndex = undefined
    }
    const forcedBreak = group.symbols.some((s) => s.kind === 'break')
    if (forcedBreak) {
      translationStartIndex = undefined
      protectedAfter.delete(i)
    } else if (noBreak) protectedAfter.add(i)
  }
  const tags = new Set<Tag>()
  const previousPoints = new Map(previous?.checkpoints.map(p => [p.index, p]))
  let prefix = 0
  let suffix = keys.length
  const equalAt = (i: number) => keys[i] === previous?.keys[i] &&
    protectedAfter.has(i) === previous?.protectedAfter.has(i)
  if (previous) {
    while (prefix < Math.min(keys.length, previous.keys.length) && equalAt(prefix)) prefix++
    // Os índices continuam sendo os da revisão Rust. Inserções/exclusões
    // que renumeram notas podem impedir a convergência; nunca adivinhe IDs.
    if (keys.length === previous.keys.length)
      while (suffix > 0 && equalAt(suffix - 1)) suffix--
  }
  let symbolsByRevision: Map<MusicSymbol, MusicSymbol> | undefined
  function currentSymbol<T extends MusicSymbol>(symbol: T): T {
    if (!previous) return symbol
    if (!symbolsByRevision) {
      symbolsByRevision = new Map()
      for (let i = 0; i < keys.length; i++) {
        if (keys[i] !== previous.keys[i]) continue
        previous.score.groups[i].symbols.forEach((s, j) => symbolsByRevision!.set(s, score.groups[i].symbols[j]))
      }
    }
    return (symbolsByRevision.get(symbol) ?? symbol) as T
  }
  function reuseRows(from: number, to: number) {
    for (let i = from; i < to; i++) {
      const old = previous!.rows[i]
      const row = { ...old, columns: old.columns.map(col => {
        const copy = geometryCopy(col, g => currentSymbol(g.symbol))
        // O custos é uma dependência para trás, calculada novamente para
        // todas as pautas depois de reunir prefixo, miolo e sufixo.
        for (const g of copy.glyphs) delete g.custos
        return copy
      }), clef: currentSymbol(old.clef), endClef: currentSymbol(old.endClef),
      clefComments: [...old.clefComments], forced: old.forced && currentSymbol(old.forced) }
      delete row.custos
      append(row)
      reusedRows.push([row, old])
    }
  }
  function sameContext(a: Checkpoint, b: Checkpoint) {
    return JSON.stringify([a.tags, a.clef, a.arcs, a.initial, a.initialIndex, a.initialWidth]) ===
      JSON.stringify([b.tags, b.clef, b.arcs, b.initial, b.initialIndex, b.initialWidth])
  }
  // Uma pausa segura fica depois da justificação, antes de iniciar outro
  // grupo, fora da capitular. O estado do arco e as marcas abertas são parte
  // da fronteira; a posição vertical e o número absoluto da pauta não são.
  function checkpoint(index: number, beforeTags: Tag[]) {
    if (!cache || columns.length || clefComments.length || clefGroup !== undefined ||
      systems.length < Math.max(1, initialLines)) return false
    const point: Checkpoint = { index, row: systems.length, tags: [...beforeTags].sort(),
      clef, arcs: drawArcs.state(), initial, initialIndex, initialWidth }
    checkpoints.push(point)
    if (!previous || index < suffix || index >= keys.length ||
      protectedAfter.has(index - 1) !== previous.protectedAfter.has(index - 1)) return false
    const old = previousPoints.get(index)
    if (!old || old.row >= previous.rows.length || !sameContext(point, old)) return false
    // O restante da entrada, as restrições de quebra e o contexto inicial
    // são iguais. Reaproveite o sufixo e recoloque cada pauta na nova altura.
    reuseRows(old.row, previous.rows.length)
    const delta = point.row - old.row
    for (const p of previous.checkpoints)
      if (p.index > index) checkpoints.push({ ...p, row: p.row + delta, clef: currentSymbol(p.clef) })
    stats!.suffixReused = previous.rows.length - old.row
    return true
  }
  let startIndex = 0
  if (previous) {
    // As decisões de quebra olham até dois grupos adiante e podem reservar
    // uma região <nlba>/tradução inteira. Retome ANTES dessas dependências.
    let safe = Math.max(0, prefix - 3)
    while (safe > 0 && (protectedAfter.has(safe - 1) || previous.protectedAfter.has(safe - 1))) safe--
    // A própria fronteira no início da região pode ter sido criada pela
    // reserva de sua largura inteira. Não reutilize essa quebra automática.
    if (safe > 0 && (protectedAfter.has(safe) || previous.protectedAfter.has(safe))) safe--
    let point: Checkpoint | undefined
    for (let i = previous.checkpoints.length - 1; i >= 0; i--) {
      const p = previous.checkpoints[i]
      if (p.index <= safe && p.row < previous.rows.length) { point = p; break }
    }
    if (point) {
      reuseRows(0, point.row)
      stats!.prefixReused = point.row
      startIndex = point.index
      initial = point.initial
      initialIndex = point.initialIndex
      initialWidth = point.initialWidth
      clef = startClef = currentSymbol(point.clef)
      drawArcs.restore(point.arcs)
      for (const tag of point.tags) tags.add(tag)
      for (const p of previous.checkpoints)
        if (p.index < startIndex) checkpoints.push({ ...p, clef: currentSymbol(p.clef) })
    }
  }
  for (let index = startIndex; index < score.groups.length; index++) {
    const group = score.groups[index]
    if (forcedBefore?.has(index)) flush(false, group.joined)
    const beforeTags = cache ? [...tags] : []
    if (checkpoint(index, beforeTags)) break
    if (stats) stats.groupsVisited++
    const formatted = lyricRuns(group.lyric, tags)
    let lyric = formatted.map((r) => r.text).join('')
    if (initialIndex < 0 && !columns.length && !systems.length && /^\p{L}/u.test(lyric)) {
      initialIndex = index
      if (initialLines) {
        const letter = Array.from(lyric)[0]
        initial = letter.toUpperCase()
        lyric = lyric.slice(letter.length)
        formatted[0].text = formatted[0].text.slice(letter.length)
      }
      const block = Math.max(
        textWidth(initial, initialSize, style.initialFont),
        textWidth(annotation, modeSize, style.modeFont),
      )
      if (block) initialWidth = block + lineGap
    }
    const symbols = [...group.symbols]
    function makeColumn() {
      if (!columns.length && symbols[0]?.kind === 'clef') {
        startClef = clef = symbols[0]
        clefGroup = index
        symbols.shift()
      }
      const col = measured(
        index,
        { ...group, symbols },
        lyric,
        formatted,
      )
      if (formatted.some((r) => r.bold || r.italic || r.underline || r.small || r.elision || r.color || r.tie))
        col.formatted = formatted
      return col
    }
    let col = makeColumn()
    if (
      col.glyphs.length ||
      col.runs.length ||
      col.above.length ||
      col.translation ||
      lyric ||
      (tool && group.lyric) ||
      (inserting && (group.lyric || !group.symbols.length))
    ) {
      const prev = columns.at(-1)
      if (prev) {
        advance(columns, col, style)
        const next = score.groups[index + 1]
        let reserve = next?.joined ? dash : 0
        // Evite abrir uma frase com uma única sílaba no fim da pauta.
        const bar = prev.glyphs[0]?.symbol
        const afterNext = score.groups[index + 2]
        const lastSyllable =
          !afterNext ||
          (index + 3 === score.groups.length && afterNext.symbols[0]?.kind === 'division')
        // Evite também deixar a última sílaba da peça sozinha em uma pauta.
        if (
          next?.joined &&
          ((prev.bar && bar.kind === 'division' && bar.sign === '::') ||
            (lastSyllable && !col.joined && next.lyric))
        ) {
          const second = lookahead(index + 1, next)
          advance([col], second, style)
          reserve =
            second.x -
            col.x +
            Math.max(second.musicRight, second.textRight) -
            Math.max(col.musicRight, col.textRight)
        }
        // Uma divisão interna pode separar dois trechos da mesma sílaba.
        if (next?.symbols[0]?.kind === 'division') {
          reserve = lineGap * (style.barGap / 100 + 1 / 2)
          const after = score.groups[index + 2]
          if (next.joined && after?.joined && !after.lyric) {
            const tail = measured(index + 2, after, '')
            reserve += tail.musicLeft + tail.musicRight
          }
        }
        if (protectedAfter.has(index) && !protectedAfter.has(index - 1)) {
          const future = [col]
          for (let j = index + 1; j < score.groups.length && protectedAfter.has(j - 1); j++) {
            const g = score.groups[j]
            const following = lookahead(j, g)
            advance(future, following, style)
            future.push(following)
          }
          const tail = future.at(-1)!
          reserve = Math.max(
            reserve,
            tail.x -
              col.x +
              Math.max(tail.musicRight, tail.textRight) -
              Math.max(col.musicRight, col.textRight),
          )
        }
        const limit = right - (next && style.custos ? lineGap : 0)
        if (
          !protectedAfter.has(index - 1) &&
          !col.bar &&
          col.x - col.shrink + Math.max(col.musicRight, col.textRight) + reserve > limit
        ) {
          flush(false, col.joined)
          // Uma clave escrita que acaba de cair na nova pauta tem um caminho
          // especial no código abaixo. Não retome no meio desse tratamento.
          if (symbols[0]?.kind !== 'clef' && checkpoint(index, beforeTags)) break
          // A clave escrita no início da nova pauta substitui a repetição automática.
          if (symbols[0]?.kind === 'clef') {
            col = makeColumn()
            if (!symbols.length && !group.lyric && !col.runs.length) {
              clefComments.push(...group.comments)
              continue
            }
          }
        }
      }
      if (!columns.length) {
        col.x = start() + Math.max(col.musicLeft, col.textLeft - lineGap / 2)
        col.shrink = 0
      }
      for (const symbol of symbols) if (symbol.kind === 'clef') clef = symbol
      columns.push(col)
    } else {
      const anchor = columns.at(-1)?.comments ?? clefComments
      anchor.push(...group.comments)
    }
    const forced = symbols.find((s) => s.kind === 'break')
    if (forced && index < score.groups.length - 1) {
      flush(false, score.groups[index + 1].joined, forced)
    }
  }
  // Uma peça vazia recebe uma pauta provisória só durante a inserção.
  if (inserting && !systems.length && !columns.length) {
    const empty = { comments: [], lyric: '', joined: false, symbols: [] }
    const col = column(score.groups.length, empty, '', score.lines, textSize, style, placement, [])
    col.x = start() + noteWidth / 2
    columns.push(col)
  }
  flush(true)
  placeCustodes(systems, score, style)
  const comments = [...score.comments]
  if (clefComments.length) {
    const anchor = systems.at(-1)?.columns.at(-1)?.comments ?? comments
    anchor.push(...clefComments)
  }
  const first = systems[0]
  const lastInitial = systems[Math.min(initialLines, systems.length) - 1] ?? first
  const initialY = lastInitial ? lastInitial.y + lastInitial.lyricY : 0
  // Se a peça for curta ou a inicial for grande, mova o modo acima dela.
  const visibleSize = systems.length < initialLines ? initialSize / initialLines : initialSize
  const capTop = initialY - (visibleSize * 4) / 5
  const modeY = first ? Math.min(first.y + lineGap / 2, capTop) : 0
  const top = annotation ? modeY - (modeSize * 2) / 3 : capTop
  const offset = initial ? Math.max(0, margin + header - top) : 0
  for (const row of systems) row.y += offset
  for (const [row, old] of reusedRows) {
    if (row.custos === old.custos && row.columns.every((col, i) =>
      col.comments.length === old.columns[i].comments.length &&
      col.comments.every((comment, j) => comment === old.columns[i].comments[j]) &&
      col.glyphs.every((glyph, j) => glyph.custos === old.columns[i].glyphs[j].custos)))
      visualRows.set(row, rowVisualKey(old))
  }
  const height = Math.ceil(paperWidth * Math.max(297 / 210, (y + offset + margin) / width))
  if (cache) cache.previous = { signature, score, keys, protectedAfter, geometry, checkpoints, rows: systems }
  return {
    placement,
    systems,
    initial,
    initialIndex,
    comments,
    margin,
    width,
    height,
    bottom,
    textSize,
    initialSize: visibleSize,
    headings,
    modeSize,
    annotation,
    initialX: margin + initialWidth / 2,
    initialY: initialY + offset,
    modeY: modeY + offset,
  }
}

// O custos antecipa a nota seguinte na clave que o músico ainda está lendo.
// Atravessar uma mudança de clave pode exigir um deslocamento de oitava.
function placeCustodes(rows: System[], score: Score, style: Engraving) {
  const key = (c: Clef) => 2 * c.line - (c.key === 'f' ? 4 : 1)
  const suppressed = new Set<MusicSymbol>()
  const noAutomaticAfter = new Set<MusicSymbol>()
  let prior: MusicSymbol | undefined
  let written = false
  for (const group of score.groups) {
    for (const symbol of group.symbols) {
      if (symbol.kind === 'note') written = false
      if (symbol.kind === 'custos') {
        written = true
        if (prior) noAutomaticAfter.add(prior)
      }
      if (symbol.kind !== 'space' && symbol.kind !== 'break') prior = symbol
      if (written && (symbol.kind === 'clef' || symbol.kind === 'break')) suppressed.add(symbol)
    }
  }
  let next: number | undefined
  function anticipate(c: Clef) {
    if (next === undefined) return
    let pos = next + key(c)
    while (pos < 0) pos += 7
    while (pos > 2 * score.lines + 4) pos -= 7
    return ((2 * score.lines + 1 - pos) * lineGap) / 2
  }
  for (let i = rows.length - 1; i >= 0; i--) {
    const row = rows[i]
    const glyphs = row.columns.flatMap((c) => c.glyphs)
    const last = glyphs.at(-1)?.symbol
    if (
      (row.forced?.custos ?? style.custos) &&
      last?.kind !== 'custos' &&
      (!last || !noAutomaticAfter.has(last)) &&
      (!row.forced || !suppressed.has(row.forced))
    )
      row.custos = anticipate(row.endClef)
    let clef = row.clef
    const previous = new Map<Clef, Clef>()
    for (const g of glyphs) {
      if (g.symbol.kind !== 'clef') continue
      previous.set(g.symbol, clef)
      clef = g.symbol
    }
    for (let j = glyphs.length - 1; j >= 0; j--) {
      const g = glyphs[j]
      const s = g.symbol
      if (s.kind === 'note') next = staffIndex(s.position) - key(clef)
      if (s.kind === 'clef') {
        clef = previous.get(s)!
        if (style.custos && !suppressed.has(s)) g.custos = anticipate(clef)
      }
      if (s.kind === 'custos') g.custos = s.pitch ? noteY(s.pitch, score.lines) : anticipate(clef)
    }
  }
}

// Valores nominais em pixels da página exportada, antes da justificação.
export function pixelBases(style: Engraving, lines: number) {
  const gap = paperWidth / 74
  const unit = (gap * style.scale) / 100
  const text = (unit * 1.25 * style.textSize) / 100
  return {
    scale: gap,
    nabcSize: unit,
    margin: (paperWidth * 20) / 210,
    staffWeight: unit / 13,
    textSize: unit * 1.25,
    initialSize: unit * (lines + 1) * Math.max(1, Number(style.initialLines)),
    titleSize: 2 * unit,
    subtitleSize: 1.2 * unit,
    commentarySize: unit,
    aboveSize: text * 0.85,
    chordSize: text * 0.85,
    modeSize: unit * 1.25,
    textGap: text * 1.5,
    systemGap: unit * 0.75 + text / 4,
    syllableGap: unit * 0.8,
    wordGap: unit,
    neumeGap: unit / 4,
    barGap: (unit * 2) / 3,
    hyphenThreshold: (textWidth('-', text, style.textFont) * 2) / 3,
  }
}
