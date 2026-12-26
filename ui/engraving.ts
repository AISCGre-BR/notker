import { fontRoles, loadedFonts, musicFonts, textFonts } from './fonts'
// As opções numéricas são percentuais. A escala altera o tamanho impresso,
// enquanto o zoom pertence apenas à janela do editor.
export const defaults = {
  musicFont: musicFonts[0],
  textFont: textFonts[0],
  titleFont: textFonts[0],
  initialFont: textFonts[0],
  modeFont: textFonts[0],
  firstNabc: 'auto',
  nabcMode: 'auto',
  nabcTop: 'grelaon',
  nabcSingle: 'auto',
  gallAlignment: 'full',
  laonAlignment: 'full',
  nabcSize: 100,
  gallColor: '#982e28',
  laonColor: '#252525',
  scale: 100,
  margin: 100,
  staffWeight: 100,
  textSize: 100,
  titleSize: 100,
  modeSize: 100,
  initialSize: 100,
  textGap: 100,
  systemGap: 100,
  syllableGap: 100,
  wordGap: 100,
  neumeGap: 100,
  barGap: 100,
  hyphenThreshold: 100,
  staffColor: '#000000',
  musicColor: '#000000',
  textColor: '#000000',
  titleColor: '#000000',
  initialColor: '#000000',
  modeColor: '#000000',
  rubricColor: '#000000',
  symbolColor: '#b22222',
  initialLines: '1',
  centering: 'vowel',
  lastLine: 'full',
  mode: 'lower',
  title: false,
  staff: true,
  notes: true,
  clef: true,
  custos: true,
}
export type Engraving = typeof defaults
export const sliders = [
  ['nabcSize', 'Neumas NABC', 60, 180],
  ['scale', 'Tamanho da partitura', 65, 160],
  ['margin', 'Margens', 50, 150],
  ['staffWeight', 'Espessura das linhas', 50, 200],
  ['textSize', 'Tamanho da letra', 70, 150],
  ['titleSize', 'Tamanho do título', 50, 200],
  ['initialSize', 'Tamanho da capitular', 60, 140],
  ['modeSize', 'Tamanho do modo', 60, 200],
  ['textGap', 'Pauta e letra', 60, 180],
  ['systemGap', 'Entre pautas', 70, 200],
  ['syllableGap', 'Entre sílabas', 50, 200],
  ['wordGap', 'Entre palavras', 50, 200],
  ['neumeGap', 'Entre neumas', 50, 200],
  ['barGap', 'Ao redor das barras', 50, 200],
  ['hyphenThreshold', 'Espaço mínimo para hífen', 80, 200],
] as const
export const colors = [
  ['gallColor', 'São Galo'],
  ['laonColor', 'Laon'],
  ['staffColor', 'Pauta'],
  ['musicColor', 'Notas e claves'],
  ['textColor', 'Letra'],
  ['titleColor', 'Título'],
  ['initialColor', 'Capitular'],
  ['modeColor', 'Modo'],
  ['rubricColor', 'Rubricas'],
  ['symbolColor', '℣ ℟ Ⱥ'],
] as const
export const choices = {
  firstNabc: ['auto', 'gregall', 'grelaon'],
  nabcMode: ['auto', 'above', 'below', 'triplex', 'hidden'],
  nabcTop: ['grelaon', 'gregall'],
  gallAlignment: ['full', 'neume'],
  laonAlignment: ['full', 'neume'],
  nabcSingle: ['auto', 'gregall', 'grelaon'],
  musicFont: musicFonts,
  textFont: textFonts,
  titleFont: textFonts,
  initialFont: textFonts,
  modeFont: textFonts,
  initialLines: ['0', '1', '2'],
  centering: ['vowel', 'syllable', 'firstletter'],
  lastLine: ['full', 'short', 'justify'],
  mode: ['lower', 'upper', 'hidden'],
}

const version = 3
export const engravingText = (style: Engraving) => JSON.stringify({ ...style, version })

/** Só o que difere do padrão, para presets e para o cabeçalho da partitura. */
export function engravingDiff(style: Engraving): Partial<Engraving> {
  const keys = Object.keys(defaults) as (keyof Engraving)[]
  return Object.fromEntries(
    keys.filter((key) => style[key] !== defaults[key]).map((key) => [key, style[key]]),
  )
}

/** Aceita só valores válidos. O restante fica com o padrão. */
export function parseEngraving(source: unknown): Engraving {
  const style = { ...defaults }
  if (!source || typeof source !== 'object' || Array.isArray(source)) return style
  const saved = source as Record<string, any>
  for (const [key, , min, max] of sliders)
    if (Number.isFinite(saved[key]) && saved[key] >= min && saved[key] <= max)
      style[key] = saved[key]
  for (const [key] of colors) if (/^#[0-9a-f]{6}$/i.test(saved[key])) style[key] = saved[key]
  for (const key of Object.keys(choices) as (keyof typeof choices)[])
    if (choices[key].includes(saved[key])) style[key] = saved[key]
  // Uma fonte desinstalada volta ao padrão.
  for (const [key] of fontRoles) if (loadedFonts.has(saved[key])) style[key] = saved[key]
  for (const key of ['title', 'staff', 'notes', 'clef', 'custos'] as const)
    if (typeof saved[key] === 'boolean') style[key] = saved[key]
  return style
}

export function readEngraving(): Engraving {
  try {
    const saved = JSON.parse(localStorage.getItem('notker.engraving') ?? '{}')
    const style = parseEngraving(saved)
    // Até a 0.2.0, São Galo era só o valor inicial e não uma escolha.
    if (!saved.version && saved.firstNabc === 'gregall') style.firstNabc = 'auto'
    // Antes da versão 3, o título seguia a letra e o modo seguia as rubricas.
    if (!(saved.version >= 3)) {
      style.titleColor = style.textColor
      style.modeColor = style.rubricColor
      style.modeSize = style.textSize
      if (style.rubricColor !== defaults.rubricColor) style.symbolColor = style.rubricColor
    }
    // Conserve as escolhas de quem ocultou uma ou ambas as tradições na 0.6.
    if (!saved.nabcMode && (saved.gall === false || saved.laon === false)) {
      if (saved.gall === false && saved.laon === false) style.nabcMode = 'hidden'
      else {
        style.nabcMode = saved.gall === false ? 'above' : 'below'
        style.nabcSingle = saved.gall === false ? 'grelaon' : 'gregall'
      }
    }
    return style
  } catch {
    // WebViews sem armazenamento local ainda permitem mudanças na sessão.
    return { ...defaults }
  }
}
