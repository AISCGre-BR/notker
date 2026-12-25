// Preferências do editor. A aparência da partitura fica em engraving.ts.
export const startViews = { score: 'Partitura', split: 'Dividido', code: 'Código' } as const
export const startScreens = { search: 'Busca no GregoBase', blank: 'Partitura em branco' } as const
export type Preferences = {
  view: keyof typeof startViews
  start: keyof typeof startScreens
  /** Ouvir a nota ao inserir ou mudar a altura. */
  audition: boolean
  tempo: number
}
export const preferenceDefaults: Preferences = {
  view: 'score',
  start: 'search',
  audition: true,
  tempo: 90,
}
export const clampTempo = (value: number) => Math.max(30, Math.min(240, Math.round(value) || 90))

export function readPreferences(): Preferences {
  const next = { ...preferenceDefaults }
  try {
    const saved = JSON.parse(localStorage.getItem('notker.preferences') ?? '{}')
    if (Object.hasOwn(startViews, saved.view)) next.view = saved.view
    if (Object.hasOwn(startScreens, saved.start)) next.start = saved.start
    if (typeof saved.audition === 'boolean') next.audition = saved.audition
    if (Number.isFinite(saved.tempo)) next.tempo = clampTempo(saved.tempo)
  } catch {
    // Sem preferências legíveis, valem os padrões.
  }
  return next
}
