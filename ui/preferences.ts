import type { InjectionKey, Ref } from 'vue'
// Preferências do editor. A aparência da partitura fica em engraving.ts.
export const startViews = { score: 'Partitura', split: 'Dividido', code: 'Código' } as const
export const startScreens = { welcome: 'Tela inicial', blank: 'Partitura em branco' } as const
/** De que lado da sílaba clicada entra a quebra de linha. */
export const breakSides = { after: 'Depois da sílaba clicada', before: 'Antes da sílaba clicada' } as const
export type BreakSide = keyof typeof breakSides
export type Preferences = {
  view: keyof typeof startViews
  start: keyof typeof startScreens
  /** Ouvir a nota ao inserir ou mudar a altura. */
  staffLetters: boolean
  rhythm: boolean
  audition: boolean
  tempo: number
  /** Painel lateral aberto. Recolhido, ele mostra só os ícones. */
  sidebar: boolean
  /** Põe o ponto depois de ℣, ℟ e Ⱥ ao inseri-los. */
  symbolDot: boolean
  breakSide: BreakSide
  /** Nome gravado nos arquivos exportados. Vazio, nada é gravado. */
  author: string
  /** Leva o GABC dentro do PDF, PNG ou SVG exportado. */
  embedSource: boolean
}
export const preferenceDefaults: Preferences = {
  view: 'score',
  start: 'welcome',
  staffLetters: false,
  rhythm: false,
  audition: true,
  tempo: 90,
  sidebar: false,
  symbolDot: true,
  breakSide: 'after',
  author: '',
  embedSource: false,
}
/** Leva a preferência do ponto às barras de símbolos das várias janelas. */
export const symbolDot: InjectionKey<Readonly<Ref<boolean>>> = Symbol('ponto')
/** Leva o lado da quebra às pautas da janela principal e da janela da sílaba. */
export const staffLetters: InjectionKey<Readonly<Ref<boolean>>> = Symbol('letras GABC')
export const breakSide: InjectionKey<Readonly<Ref<BreakSide>>> = Symbol('quebra')
export const clampTempo = (value: number) => Math.max(30, Math.min(240, Math.round(value) || 90))

export function readPreferences(): Preferences {
  const next = { ...preferenceDefaults }
  try {
    const saved = JSON.parse(localStorage.getItem('notker.preferences') ?? '{}')
    if (Object.hasOwn(startViews, saved.view)) next.view = saved.view
    if (Object.hasOwn(startScreens, saved.start)) next.start = saved.start
    if (Object.hasOwn(breakSides, saved.breakSide)) next.breakSide = saved.breakSide
    for (const key of ['staffLetters','rhythm','audition', 'sidebar', 'symbolDot', 'embedSource'] as const)
      if (typeof saved[key] === 'boolean') next[key] = saved[key]
    if (typeof saved.author === 'string') next.author = saved.author
    if (Number.isFinite(saved.tempo)) next.tempo = clampTempo(saved.tempo)
  } catch {
    // Sem preferências legíveis, valem os padrões.
  }
  return next
}
