import { readUnit, type NabcUnit } from './nabcEdit'
import metrics from '../render/data/nabc-metrics.json'
import type { Score } from './model'
import type { Engraving } from './engraving'

export const traditions = { gregall: 'São Galo', grelaon: 'Laon' }
export type Tradition = keyof typeof traditions
// O GABC não diz a tradição do primeiro campo, mas muitos códigos só existem em
// uma das fontes. No automático, vale a ordem que deixa menos campos sem desenho.
// O empate fica com São Galo, como no Gregorio. O renderizador em Rust repete a regra.
const detected = new WeakMap<Score, Tradition>()
// A decisão é global, mas a validade do código em cada tradição é local e
// depende só das tabelas estáticas. Não redesenhe todos os campos a cada IPC.
const validity = new Map<string, boolean>()
function unsupported(source: string, font: Tradition) {
  const key = font + '\0' + source
  let missing = validity.get(key)
  if (missing === undefined) {
    missing = shapeNabc(source, font, 1).unsupported.length > 0
    if (validity.size >= 2048) validity.clear()
    validity.set(key, missing)
  }
  return missing
}
function detect(score: Score): Tradition {
  const family = score.headers?.find(([key]) => key === 'x-notker-family')?.[1]
  if (family === 'laon') return 'grelaon'
  if (family === 'stgall') return 'gregall'
  let first = detected.get(score)
  if (!first) {
    const segments = score.groups.flatMap((g) => g.segments ?? [])
    const missing = (first: Tradition) =>
      segments.flatMap((s) =>
        s.fields.slice(0, 2).filter((source, layer) => {
          const font = layer === 0 ? first : otherTradition(first)
          return unsupported(source, font)
        }),
      ).length
    first = missing('grelaon') < missing('gregall') ? 'grelaon' : 'gregall'
    detected.set(score, first)
  }
  return first
}
export function tradition(score: Score, style: Engraving, layer: number): Tradition {
  const first = style.firstNabc === 'auto' ? detect(score) : (style.firstNabc as Tradition)
  return layer === 0 ? first : otherTradition(first)
}
export const otherTradition = (font: string): Tradition =>
  font === 'gregall' ? 'grelaon' : 'gregall'

export type NabcTool = { font: Tradition; code: string; split: boolean }
export type NabcPlacement = { above?: Tradition; below?: Tradition }

// A disposição vale para a peça inteira. Um campo vazio em uma sílaba não
// desloca a outra tradição nem muda o índice usado na edição do GABC.
export function nabcFonts(score: Score, style: Engraving) {
  return [0, 1]
    .filter((i) => score.groups.some((g) => g.segments?.some((s) => s.fields[i]?.trim())))
    .map((i) => tradition(score, style, i))
}

export function nabcPlacement(fonts: Tradition[], style: Engraving): NabcPlacement {
  if (!fonts.length || style.nabcMode === 'hidden') return {}
  if (style.nabcMode === 'above' || style.nabcMode === 'below') {
    const font = style.nabcSingle === 'auto' ? fonts[0] : fonts.find((f) => f === style.nabcSingle)
    return { [style.nabcMode]: font }
  }
  if (style.nabcMode === 'auto' && fonts.length === 1) return { above: fonts[0] }
  return {
    above: fonts.find((f) => f === style.nabcTop),
    below: fonts.find((f) => f !== style.nabcTop),
  }
}

// Mostre o destino durante a inserção, mesmo antes de existir o primeiro
// campo. Não mude as preferências nem a disposição de uma exportação.
export function insertionPlacement(score:Score,style:Engraving,font:Tradition) {
  const fonts=nabcFonts(score,style)
  if(!fonts.includes(font)) fonts.splice(tradition(score,style,0)===font?0:1,0,font)
  const placement=nabcPlacement(fonts,style)
  const hidden=placement.above!==font && placement.below!==font
  if(hidden) {
    if(placement.above) placement.below=font
    else placement.above=font
  }
  return {placement,hidden}
}

export const alignment = (style: Engraving, font: Tradition) =>
  font === 'gregall' ? style.gallAlignment : style.laonAlignment
export const layerColor = (style: Engraving, font: Tradition) =>
  font === 'gregall' ? style.gallColor : style.laonColor
export const palette = [
  'vi',
  'pu',
  'ta',
  'un',
  'gr',
  'pe',
  'cl',
  'po',
  'to',
  'ci',
  'sc',
  'pf',
  'sf',
  'tr',
  'st',
  'ds',
  'ts',
  'bv',
  'tv',
  'pr',
  'or',
  'sa',
  'qi',
  'ql',
  'vs',
  'ni',
  'oc',
  'pi',
  'pq',
  'pt',
  'tg',
]
const tables: Record<Tradition, Record<string, number[]>> = metrics
// Grafias equivalentes em São Galo. Prefira sempre a forma própria da fonte.
const aliases: Record<string, string> = {
  'ci~': 'cl>',
  'pe~': 'ta>',
  'vs~': 'ta>',
  'pf~': 'po>',
  'sc~': 'pe>2',
  'sa~': 'pe>2',
  suu1: 'ta-',
  ppu1: 'ta-',
  pfG: 'sfM',
  'cl~': 'vi>',
  'pr~': 'vs>',
  visu2: 'ci',
  'vi-su2': 'ci-',
  visu3: 'ci1',
  visu1sux1: 'ci>',
  clSsut1: 'ciG',
  clSsu2: 'ciG1',
  visu1suw1: 'ciM',
  'vi-su1suw1': 'ciM-',
  visu1sut1: 'ciS',
  visut2: 'ciS1',
  visu2lsc3: 'cilsc3',
  vipp2: 'sc',
  'vi-ppt2': 'sc-',
  vipp3: 'sc1',
  'vi>pp2': 'sc>',
  peppt1: 'scG',
  vippt2: 'scS',
  'ta>ppt1': 'sc~',
  clpp2: 'sf',
  'cl-ppt2': 'sf-',
  'cl>pp2': 'sf>',
  toppt1: 'sfG',
  clMpp2: 'sfM1',
  clppt2: 'sfS',
  clpp2lsc2: 'sflsc2',
  ciSppt1: 'vippt1su1sut1',
  cippt1: 'vippt1su2',
  cippt1lsc3: 'vippt1su2lsc3',
  cippu1: 'vippu1su2',
  cippu1lsc3: 'vippu1su2lsc3',
  clppt1: 'toG',
  'pf!cl~': 'cl!po>',
  'pf!cl~ppt1': 'cl!po>ppt1',
}
// Os nomes das fontes seguem a sintaxe NABC. Puncta auxiliares e
// letras significativas precisam de um neuma para receber o sinal.
export function nabcCatalog(font: Tradition) {
  const keys = Object.keys(tables[font])
  return {
    neumes: keys.filter((key) => !/^(pp|su|ls|lt)/.test(key)),
    puncta: Array.from(new Set([...keys, ...Object.keys(aliases)]))
      .filter((key) => /^(pp|su)/.test(key) && character(font, key))
      .sort(),
    letters: keys.filter((key) => /^l[st]/.test(key)),
  }
}

// Indexe as permutações pela posição das letras. A ordem das letras na
// mesma posição continua significativa. Evita permutar entradas arbitrárias.
function normalizeLetters(key: string) {
  const at = key.search(/l[st]/)
  if (at === -1) return key
  const suffix = key.slice(at)
  const letters = suffix.match(/l[st][a-z+\-]+[1-9]/g)
  if (!letters || letters.join('') !== suffix || letters.length < 2) return key
  return key.slice(0, at) + letters.sort((a, b) => Number(a.at(-1)) - Number(b.at(-1))).join('')
}
function indexedLetters(font: Tradition) {
  const index = new Map<string, number[]>()
  for (const [key, value] of Object.entries(tables[font])) {
    if (/l[st].*l[st]/.test(key)) index.set(normalizeLetters(key), value)
  }
  return index
}
const compounds = { gregall: indexedLetters('gregall'), grelaon: indexedLetters('grelaon') }
function metric(font: Tradition, key: string) {
  const table = tables[font]
  return (
    table[key] ??
    (font === 'gregall' ? table[aliases[key]] : undefined) ??
    compounds[font].get(normalizeLetters(key))
  )
}
export function character(font: Tradition, key: string) {
  const item = metric(font, key)
  return item ? String.fromCodePoint(item[0]) : ''
}
export type NabcSign = { char: string; x: number; y: number; missing: boolean; unit: number }
export type NabcRun = ReturnType<typeof shapeNabc>

export function nabcStep(font: Tradition, size: number) {
  return { x: size * 0.26, y: (size * tables[font].cl[5]) / 4000 }
}

// Métricas em milésimos de em, com o eixo vertical orientado para baixo.
export function shapeNabc(source: string, font: Tradition, size: number) {
  const scale = size / 1000
  const signs: NabcSign[] = []
  const units: NabcUnit[] = []
  const bounds: { left: number; right: number; top: number; bottom: number }[] = []
  const unsupported: string[] = []
  let x = 0,
    left = 0,
    right = 0,
    top = -500,
    bottom = 0
  let firstMargin = 0,
    lastMargin = 0
  function draw(m: number[], at: number, y: number, missing = false) {
    const [id, , xMin, yMin, xMax, yMax] = m
    signs.push({
      char: String.fromCodePoint(id),
      x: at * scale,
      y: y * scale,
      missing,
      unit: units.length - 1,
    })
    const box = bounds[units.length - 1]
    box.left = Math.min(box.left, (at + xMin) * scale)
    box.right = Math.max(box.right, (at + xMax) * scale)
    box.top = Math.min(box.top, (y - yMax) * scale)
    box.bottom = Math.max(box.bottom, (y - yMin) * scale)
    left = Math.min(left, at + xMin)
    right = Math.max(right, at + xMax)
    top = Math.min(top, y - yMax)
    bottom = Math.max(bottom, y - yMin)
  }
  function compose(unit: NabcUnit) {
    const { key, additions, bases } = unit
    if (!key || /^(pp|su|ls|lt)/.test(key)) return false
    const y = ((5 - bases[0].level) * tables[font].cl[5]) / 4
    const codes = additions.map((a) => a.code)
    const pp = codes.filter((c) => c.startsWith('pp')).join('')
    const su = codes.filter((c) => c.startsWith('su')).join('')
    const letters = codes.filter((c) => c.startsWith('l'))
    const center = letters.filter((s) => s.endsWith('5')).join('')
    const outside = letters.filter((s) => !s.endsWith('5'))
    // O centro precisa fazer parte do glifo. Entre os desenhos disponíveis,
    // prefira o que incorpora mais sinais, como no GregorioTeX.
    const candidates = []
    for (const prefix of pp ? [pp, ''] : ['']) {
      for (const suffix of su ? [su, ''] : ['']) {
        const pre = !prefix && pp ? metric(font, pp) : undefined
        const post = !suffix && su ? metric(font, su) : undefined
        if ((!prefix && pp && !pre) || (!suffix && su && !post)) continue
        const stem = key + prefix + suffix + center
        const full = outside.length ? metric(font, stem + outside.join('')) : undefined
        const main = full ?? metric(font, stem)
        if (!main) continue
        const weight = Number(!!prefix) + Number(!!suffix) + (full ? outside.length : 0)
        candidates.push({ main, pre, post, full, weight, suffix })
      }
    }
    if (!candidates.length) return false
    const { main, pre, post, full } = candidates.sort(
      (a, b) =>
        b.weight - a.weight ||
        Number(!!b.suffix) - Number(!!a.suffix) ||
        Number(!!b.full) - Number(!!a.full),
    )[0]
    const extra: { position: number; m: number[] }[] = []
    if (!full) {
      for (const code of outside) {
        const m = metric(font, code.slice(0, -1))
        if (!m) return false
        extra.push({ position: Number(code.at(-1)) - 1, m })
      }
    }
    const widths = Array(9).fill(0)
    for (const l of extra) widths[l.position] += l.m[1]
    const parts = [pre, main, post].filter((part): part is number[] => !!part)
    const w = parts.reduce((width, part) => width + part[1], 0)
    const high = Math.max(...parts.map((part) => part[5]))
    const low = Math.min(...parts.map((part) => part[3]))
    const overhang = Math.max(0, (Math.max(widths[1], widths[7]) - w) / 2)
    const margin = Math.max(widths[0], widths[3], widths[6])
    if (units.length === 1) firstMargin = margin + overhang
    lastMargin = Math.max(widths[2], widths[5], widths[8]) + overhang
    const start = x + margin + overhang
    const used = Array(9).fill(0)
    // Desenhe na ordem de leitura da caixa TeX, mantendo juntas as letras
    // de uma mesma posição e reservando as laterais das letras largas.
    function drawLetters(col: number) {
      for (const { position: p, m } of extra) {
        if (p % 3 !== col) continue
        const row = Math.floor(p / 3)
        const at =
          [start - overhang - widths[p], start + (w - widths[p]) / 2, start + w + overhang][col] +
          used[p]
        const middle = (m[5] + m[3]) / 2
        const py =
          col === 1
            ? row === 0
              ? y - high + m[3] - 30
              : y - low + m[5] + 30
            : y - [high, (high + low) / 2, low][row] + middle
        draw(m, at, py)
        used[p] += m[1]
      }
    }
    drawLetters(0)
    x = start
    for (const part of parts) {
      draw(part, x, y)
      x += part[1]
    }
    drawLetters(1)
    drawLetters(2)
    x += lastMargin
    return true
  }
  for (let i = 0; i < source.length;) {
    const c = source[i]
    if (c === '/' || c === '\x60' || c === ' ') {
      x += c === '\x60' ? -260 : 260
      i++
      continue
    }
    const unit = readUnit(source, i)
    units.push(unit)
    bounds.push({ left: Infinity, right: -Infinity, top: Infinity, bottom: -Infinity })
    if (!compose(unit)) {
      lastMargin = 0
      unsupported.push(unit.code)
      draw([63, 530, 0, 0, 530, 750], x, 0, true)
      x += 590
    }
    i = unit.end
  }
  return {
    signs,
    units,
    bounds,
    unsupported,
    // O avanço define a âncora. Os limites de tinta servem para evitar colisões.
    center: (x * scale) / 2,
    bodyCenter: ((x + firstMargin - lastMargin) * scale) / 2,
    left: Math.min(x, left) * scale,
    right: Math.max(x, right) * scale,
    top: top * scale,
    bottom: bottom * scale,
  }
}

// Revise também camadas temporariamente ocultas. O endereço sempre usa
// os índices do documento, independentemente da posição na pauta.
export function nabcIssues(score: Score, style: Engraving) {
  const issues: {
    group: number
    index?: number
    segment: number
    layer: number
    codes: string[]
  }[] = []
  if (score.nabc)
    score.groups.forEach((g, group) =>
      g.segments?.forEach((s, segment) =>
        s.fields.slice(0, 2).forEach((source, layer) => {
          if (!source) return
          const { unsupported } = shapeNabc(source, tradition(score, style, layer), 1)
          if (unsupported.length)
            issues.push({
              group,
              index: s.count ? s.first : undefined,
              segment,
              layer,
              codes: unsupported,
            })
        }),
      ),
    )
  return issues
}
