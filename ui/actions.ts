// Uma única lista alimenta a barra de menus e a busca de ações.
export type MenuAction = {
  id: string
  label: string
  disabledReason?: string
  run: () => void
  shortcut?: string
  disabled?: boolean
  checked?: boolean
  /** Inicia um bloco separado dentro do menu. */
  separator?: boolean
  /** Título acima da ação, para o bloco que ela inicia. */
  heading?: string
  /** Aparece só na busca de ações, para não alongar os menus. */
  searchOnly?: boolean
  /** Vale também na tela inicial, sem partitura aberta. */
  anytime?: boolean
  /** Outros nomes pelos quais alguém procuraria a ação. */
  keywords?: string
}
export type Menu = { label: string; actions: MenuAction[] }

/** Ignora acentos e maiúsculas nas buscas. */
export const fold = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/**
 * Todas as palavras precisam aparecer no menu, no nome ou nos sinônimos, sem acentos. Quem procura
 * uma ação indisponível a encontra no fim da lista, para saber que ela existe.
 */
export function searchActions(menus: Menu[], query: string) {
  const words = fold(query).split(/\s+/).filter(Boolean)
  const found = menus
    .flatMap((menu) => menu.actions.map((action) => ({ menu: menu.label, action })))
    .filter(({ menu, action }) => {
      const text = fold([menu, action.label, action.keywords].join(' '))
      return words.every((word) => text.includes(word))
    })
  // O nome vale mais que o sinônimo.
  const named = ({ action }: (typeof found)[number]) =>
    words.every((word) => fold(action.label).includes(word))
  const ready = found.filter(({ action }) => !action.disabled)
  return [
    ...ready.filter(named),
    ...ready.filter((item) => !named(item)),
    ...(words.length ? found.filter(({ action }) => action.disabled) : []),
  ]
}

/** Stable identity independent of language, shortcut and dynamic labels. */
export function indexActions(menus: Menu[]) {
  const index = new Map<string, MenuAction>()
  for (const menu of menus)
    for (const action of menu.actions) {
      if (!action.id || index.has(action.id))
        throw new Error('ID de ação ausente ou repetido: ' + action.id)
      index.set(action.id, action)
    }
  return index
}
export function runAction(action: MenuAction) {
  if (!action.disabled) action.run()
}
