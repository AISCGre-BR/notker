import type { InjectionKey, Ref } from 'vue'
// Preferências do editor. A aparência da partitura fica em engraving.ts.
export const startViews = { score: 'Partitura', split: 'Dividido', code: 'Código' } as const
export const startScreens = { welcome: 'Tela inicial', blank: 'Partitura em branco' } as const
export type Preferences = {
  view: keyof typeof startViews
  start: keyof typeof startScreens
  /** Ouvir a nota ao inserir ou mudar a altura. */
  audition: boolean
  tempo: number
  /** Painel lateral aberto. Recolhido, ele mostra só os ícones. */
  sidebar: boolean
  /** Põe o ponto depois de ℣, ℟ e Ⱥ ao inseri-los. */
  symbolDot: boolean
}
export const preferenceDefaults: Preferences = {
  view: 'score',
  start: 'welcome',
  audition: true,
  tempo: 90,
  sidebar: false,
  symbolDot: true,
}
/** Leva a preferência do ponto às barras de símbolos das várias janelas. */
export const symbolDot: InjectionKey<Readonly<Ref<boolean>>> = Symbol('ponto')
export const clampTempo = (value: number) => Math.max(30, Math.min(240, Math.round(value) || 90))

export function readPreferences(): Preferences {
  const next = { ...preferenceDefaults }
  try {
    const saved = JSON.parse(localStorage.getItem('notker.preferences') ?? '{}')
    if (Object.hasOwn(startViews, saved.view)) next.view = saved.view
    if (Object.hasOwn(startScreens, saved.start)) next.start = saved.start
    for (const key of ['audition', 'sidebar', 'symbolDot'] as const)
      if (typeof saved[key] === 'boolean') next[key] = saved[key]
    if (Number.isFinite(saved.tempo)) next.tempo = clampTempo(saved.tempo)
  } catch {
    // Sem preferências legíveis, valem os padrões.
  }
  return next
}
