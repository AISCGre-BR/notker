import type { InjectionKey, Ref } from 'vue'
// Preferências do editor. A aparência da partitura fica em engraving.ts.
export const startViews = { score: 'Partitura', split: 'Dividido', code: 'Código' } as const
export const startScreens = { welcome: 'Tela inicial', blank: 'Partitura em branco', restore: 'Retomar última sessão' } as const
/** De que lado da sílaba clicada entra a quebra de linha. */
export const breakSides = { after: 'Depois da sílaba clicada', before: 'Antes da sílaba clicada' } as const
export type BreakSide = keyof typeof breakSides
// O motor experimental permanece disponível para testes, não para reprodução normal.
export const rhythmicInterpretationReady = false
// L7a/L22: manter o player simples até a validação auditiva do motor novo.
export const enhancedPlaybackReady = false
export type InterfaceProfile = 'beginner' | 'advanced'
export type Preferences = {
  interfaceProfile: InterfaceProfile
  toolbarCollapsed: boolean
  view: keyof typeof startViews
  start: keyof typeof startScreens
  staffLetters: boolean
  rhythm: boolean
  playChords: boolean
  /** Ganho do órgão em % do novo volume padrão. */
  chordVolume: number
  /** Ouvir a nota ao selecionar, inserir ou editar a altura. */
  audition: boolean
  tempo: number
  /** Painel lateral aberto. Recolhido, ele mostra só os ícones. */
  sidebar: boolean
  /** Põe o ponto depois de ℣, ℟ e Ⱥ ao inseri-los. */
  symbolDot: boolean
  breakSide: BreakSide
  /** Nome de tratamento local, não entra nos arquivos. */
  displayName: string
  /** Nome de autoria, independente da saudação e da autorização de exportar. */
  author: string
  includeAuthor: boolean
  /** Vazio usa a pasta Documentos/Notker resolvida pelo sistema. */
  scoreFolder: string
  /** Leva o GABC dentro do PDF, PNG ou SVG exportado. */
  embedSource: boolean
  /** Consultar em segundo plano as versões públicas do Notker. */
  checkUpdates: boolean
  /** Gravar automaticamente revisões válidas de arquivos já salvos. */
  autoSave: boolean
}
export const preferenceDefaults: Preferences = {
  interfaceProfile: 'beginner',
  toolbarCollapsed: false,
  view: 'score',
  start: 'welcome',
  staffLetters: false,
  rhythm: false,
  playChords: true,
  chordVolume: 100,
  audition: true,
  tempo: 90,
  sidebar: true,
  symbolDot: true,
  breakSide: 'after',
  displayName: '',
  author: '',
  includeAuthor: false,
  scoreFolder: '',
  embedSource: true,
  checkUpdates: true,
  autoSave: false,
}
/** Leva a preferência do ponto às barras de símbolos das várias janelas. */
export const symbolDot: InjectionKey<Readonly<Ref<boolean>>> = Symbol('ponto')
/** Leva o lado da quebra às pautas da janela principal e da janela da sílaba. */
export const staffLetters: InjectionKey<Readonly<Ref<boolean>>> = Symbol('letras GABC')
export const breakSide: InjectionKey<Readonly<Ref<BreakSide>>> = Symbol('quebra')
export const clampChordVolume = (value: number) => Number.isFinite(value) ? Math.max(0, Math.min(200, Math.round(value))) : 100
export const clampTempo = (value: number) => Math.max(30, Math.min(240, Math.round(value) || 90))

export function changeInterfaceProfile(current: Preferences, profile: InterfaceProfile): Preferences {
  return current.interfaceProfile === profile ? current : {
    ...current, interfaceProfile: profile, sidebar: profile === 'beginner',
  }
}

export function parsePreferences(raw: string | null): Preferences {
  const next = { ...preferenceDefaults }
  if (raw === null) return next
  try {
    const saved = JSON.parse(raw)
    if (!saved || typeof saved !== 'object' || Array.isArray(saved)) return next
    // Instalações antigas sem escolha explícita mantêm o comportamento anterior.
    next.embedSource = false
    next.interfaceProfile = saved.interfaceProfile === 'beginner' || saved.interfaceProfile === 'advanced'
      ? saved.interfaceProfile : 'advanced'
    next.sidebar = next.interfaceProfile === 'beginner'
    if (Object.hasOwn(startViews, saved.view)) next.view = saved.view
    if (Object.hasOwn(startScreens, saved.start)) next.start = saved.start
    if (Object.hasOwn(breakSides, saved.breakSide)) next.breakSide = saved.breakSide
    for (const key of ['staffLetters', 'rhythm', 'playChords', 'audition', 'sidebar', 'symbolDot', 'embedSource', 'toolbarCollapsed', 'checkUpdates', 'autoSave'] as const)
      if (typeof saved[key] === 'boolean') next[key] = saved[key]
    if (typeof saved.displayName === 'string') next.displayName = saved.displayName.trim().slice(0, 80)
    if (typeof saved.author === 'string') next.author = saved.author
    // Antes desta opção, fornecer um nome já autorizava os metadados.
    next.includeAuthor = typeof saved.includeAuthor === 'boolean' ? saved.includeAuthor : !!next.author.trim()
    if (typeof saved.scoreFolder === 'string') next.scoreFolder = saved.scoreFolder
    if (Number.isFinite(saved.chordVolume)) next.chordVolume = clampChordVolume(saved.chordVolume)
    if (Number.isFinite(saved.tempo)) next.tempo = clampTempo(saved.tempo)
  } catch {
    // Dados ilegíveis usam os padrões.
  }
  return next
}

export function readPreferences(): Preferences {
  try {
    return parsePreferences(localStorage.getItem('notker.preferences'))
  } catch {
    return { ...preferenceDefaults }
  }
}

/** Não confunde uma instalação nova com preferências de versões anteriores.
 * O aceite grava o próprio objeto de preferências, mesmo sem alterações. */
export function needsInitialSetup(): boolean {
  try {
    const raw = localStorage.getItem('notker.preferences')
    if (raw !== null) {
      try {
        const saved = JSON.parse(raw)
        if (saved && typeof saved === 'object' && !Array.isArray(saved)) return false
      } catch { /* Preferências ilegíveis: ofereça a configuração. */ }
    }
    return localStorage.getItem('notker.tour') !== 'visto'
  } catch {
    return true
  }
}
