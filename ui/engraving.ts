import { fontRoles, loadedFonts, musicFonts, textFonts } from './fonts'
// As opções numéricas são percentuais. A escala altera o tamanho impresso,
// enquanto o zoom pertence apenas à janela do editor.
export const defaults = {
  musicFont: musicFonts[0],
  textFont: textFonts[0],
  titleFont: textFonts[0],
  subtitleFont: textFonts[0],
  commentaryFont: textFonts[0],
  aboveFont: textFonts[0],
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
  subtitleSize: 100,
  commentarySize: 100,
  aboveSize: 100,
  chordSize: 100,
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
  subtitleColor: '#000000',
  commentaryColor: '#000000',
  initialColor: '#000000',
  modeColor: '#000000',
  rubricColor: '#000000',
  symbolColor: '#b22222',
  aboveColor: '#b22222',
  chordColor: '#000000',
  initialLines: '1',
  centering: 'vowel',
  lyricTie: 'undertie',
  lastLine: 'full',
  mode: 'lower',
  title: false,
  staff: true,
  notes: true,
  clef: true,
  custos: true,
  chords: true,
}
export type Engraving = typeof defaults
// O controle deslizante cobre a faixa usual. Um valor digitado pode ir além dela, até `limits`,
// que é o mesmo intervalo aceito pelo Rust em render/src/engraving.rs.
export const limits = (key: string) => (key === 'margin' ? [0, 300] : [25, 400])
export const clampSize = (key: string, percent: number) => {
  const [min, max] = limits(key)
  return Math.min(max, Math.max(min, Math.round(percent * 100) / 100))
}
export const sliders = [
  ['nabcSize', 'Neumas NABC', 60, 180],
  ['scale', 'Tamanho da partitura', 65, 160],
  ['margin', 'Margens', 50, 150],
  ['staffWeight', 'Espessura das linhas', 50, 200],
  ['textSize', 'Tamanho da letra', 70, 150],
  ['titleSize', 'Tamanho do título', 50, 200],
  ['subtitleSize', 'Tamanho do subtítulo', 50, 200],
  ['commentarySize', 'Tamanho da referência', 50, 200],
  ['aboveSize', 'Tamanho do texto acima da pauta', 60, 200],
  ['chordSize', 'Tamanho das cifras', 60, 200],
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
  ['subtitleColor', 'Subtítulo'],
  ['commentaryColor', 'Referência'],
  ['initialColor', 'Capitular'],
  ['modeColor', 'Modo'],
  ['rubricColor', 'Rubricas'],
  ['symbolColor', '℣ ℟ Ⱥ'],
  ['aboveColor', 'Texto acima da pauta'],
  ['chordColor', 'Cifras'],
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
  subtitleFont: textFonts,
  commentaryFont: textFonts,
  aboveFont: textFonts,
  initialFont: textFonts,
  modeFont: textFonts,
  initialLines: ['0', '1', '2'],
  centering: ['vowel', 'syllable', 'firstletter'],
  lyricTie: ['undertie', 'overtie', 'doubletie'],
  lastLine: ['full', 'short', 'justify'],
  mode: ['lower', 'upper', 'hidden'],
}

const version = 3
export const engravingText = (style: Engraving) => JSON.stringify({ ...style, version })

// Até a 0.2.1, o subtítulo e a referência seguiam o título, e o texto acima da pauta seguia a
// fonte da letra e a cor das rubricas. Um estilo que não diz nada sobre eles continua assim.
// `said` traz só o que o estilo diz: a referência segue o subtítulo, dito ou herdado.
const inherited = (style: Engraving, said: Partial<Engraving> = style) => ({
  subtitleFont: style.titleFont,
  subtitleSize: style.titleSize,
  subtitleColor: style.titleColor,
  commentaryFont: said.subtitleFont ?? style.titleFont,
  commentarySize: said.subtitleSize ?? style.titleSize,
  commentaryColor: said.subtitleColor ?? style.titleColor,
  aboveFont: style.textFont,
  aboveColor: style.rubricColor === defaults.rubricColor ? defaults.aboveColor : style.rubricColor,
})
/** Completa um estilo que guarda só as diferenças. */
export function completeEngraving(partial: Partial<Engraving>): Engraving {
  const style = { ...defaults, ...partial }
  return { ...style, ...inherited(style, partial), ...partial }
}

/** Só o que difere do padrão, para presets e para o cabeçalho da partitura. */
export function engravingDiff(style: Engraving): Partial<Engraving> {
  const keys = Object.keys(defaults) as (keyof Engraving)[]
  const base = { ...defaults, ...inherited(style) }
  return Object.fromEntries(
    keys.filter((key) => style[key] !== base[key]).map((key) => [key, style[key]]),
  )
}

/** Aceita só valores válidos. O restante fica com o padrão. */
export function parseEngraving(source: unknown): Engraving {
  const style = { ...defaults }
  if (!source || typeof source !== 'object' || Array.isArray(source)) return style
  const saved = source as Record<string, any>
  for (const [key] of sliders)
    if (Number.isFinite(saved[key]) && clampSize(key, saved[key]) === Math.round(saved[key] * 100) / 100)
      style[key] = saved[key]
  for (const [key] of colors) if (/^#[0-9a-f]{6}$/i.test(saved[key])) style[key] = saved[key]
  for (const key of Object.keys(choices) as (keyof typeof choices)[])
    if (choices[key].includes(saved[key])) style[key] = saved[key]
  // Uma fonte desinstalada volta ao padrão.
  for (const [key] of fontRoles) if (loadedFonts.has(saved[key])) style[key] = saved[key]
  for (const key of ['title', 'staff', 'notes', 'clef', 'custos', 'chords'] as const)
    if (typeof saved[key] === 'boolean') style[key] = saved[key]
  // Um valor recusado acima já voltou ao padrão e conta como dito.
  const said = Object.fromEntries(
    Object.keys(saved)
      .filter((key) => key in style)
      .map((key) => [key, style[key as keyof Engraving]]),
  )
  const base = inherited(style, said)
  for (const key of Object.keys(base) as (keyof typeof base)[])
    if (saved[key] === undefined) Object.assign(style, { [key]: base[key] })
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
      Object.assign(style, inherited(style, {}))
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
