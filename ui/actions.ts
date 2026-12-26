// Uma única lista alimenta a barra de menus e a busca de ações.
export type MenuAction = {
  label: string
  run: () => void
  shortcut?: string
  disabled?: boolean
  checked?: boolean
  /** Inicia um bloco separado dentro do menu. */
  separator?: boolean
  /** Aparece só na busca de ações, para não alongar os menus. */
  searchOnly?: boolean
  /** Vale também na tela inicial, sem partitura aberta. */
  anytime?: boolean
}
export type Menu = { label: string; actions: MenuAction[] }

/** Ignora acentos e maiúsculas nas buscas. */
export const fold = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/** Todas as palavras precisam aparecer no nome do menu ou da ação, sem acentos. */
export function searchActions(menus: Menu[], query: string) {
  const words = fold(query).split(/\s+/).filter(Boolean)
  return menus
    .flatMap((menu) => menu.actions.map((action) => ({ menu: menu.label, action })))
    .filter(({ menu, action }) => {
      const text = fold(menu + ' ' + action.label)
      return !action.disabled && words.every((word) => text.includes(word))
    })
}
