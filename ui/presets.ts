// Estilos com nome. Um preset guarda só o que difere do padrão do Notker.
import { completeEngraving, engravingDiff, parseEngraving, type Engraving } from './engraving'

export type Preset = { name: string; style: Partial<Engraving> }
/** Cabeçalho GABC com o estilo próprio da partitura. */
export const styleHeader = 'notker-style'
const red = '#e5352c'
const magenta = '#ec008c'
const crimson = 'Crimson Pro'
export const builtins: Preset[] = [
  { name: 'Padrão do Notker', style: {} },
  {
    name: 'Vermelho do Gregorio',
    style: { staffColor: red, initialColor: red, modeColor: red, rubricColor: red, symbolColor: red },
  },
  {
    // Medidas tiradas dos libretos das celebrações papais. Eles usam a Minion Pro, que não é livre.
    name: 'Livretos do Vaticano',
    style: {
      textFont: crimson,
      titleFont: crimson,
      subtitleFont: crimson,
      commentaryFont: crimson,
      aboveFont: crimson,
      initialFont: crimson,
      modeFont: crimson,
      subtitleColor: magenta,
      commentaryColor: magenta,
      initialColor: magenta,
      modeColor: magenta,
      rubricColor: magenta,
      symbolColor: magenta,
      aboveColor: magenta,
      titleSize: 65,
      subtitleSize: 105,
      commentarySize: 125,
      aboveSize: 120,
      initialLines: '0',
      mode: 'upper',
      title: true,
    },
  },
  { name: 'Leitura ampliada', style: { scale: 135, textSize: 110, systemGap: 115, staffWeight: 110 } },
]
export const styleText = (style: Engraving) => JSON.stringify(engravingDiff(style))
export const sameStyle = (style: Engraving, preset: Preset) =>
  styleText(style) === styleText(completeEngraving(preset.style))

export function readPresets(): Preset[] {
  try {
    const saved = JSON.parse(localStorage.getItem('notker.presets') ?? '[]')
    if (!Array.isArray(saved)) return []
    return saved
      .filter((p) => typeof p?.name === 'string' && p.name.trim() && p.style)
      .map((p) => ({ name: p.name.trim(), style: p.style }))
  } catch {
    return []
  }
}

export function nameError(presets: Preset[], name: string, current?: string) {
  const wanted = name.trim().toLowerCase()
  if (!wanted) return 'Dê um nome ao estilo.'
  const taken = [...builtins, ...presets].some(
    (p) => p.name.toLowerCase() === wanted && p.name !== current,
  )
  return taken ? 'Já existe um estilo com esse nome.' : ''
}

/** Lê o cabeçalho. Um JSON inválido não impede a partitura de abrir. */
export function parseStyle(text: string): Record<string, unknown> | undefined {
  try {
    const value = JSON.parse(text)
    return value && typeof value === 'object' && !Array.isArray(value) ? value : undefined
  } catch {
    return undefined
  }
}
export { parseEngraving }
