// Temas do Parchment Design. Sem o atributo, vale a preferência do sistema.
export const themes = { auto: 'Automático', light: 'Pergaminho', dark: 'Vigília' } as const
export type Theme = keyof typeof themes

export function readTheme(): Theme {
  try {
    const saved = localStorage.getItem('notker.theme')
    if (saved && saved in themes) return saved as Theme
  } catch {
    // Sem armazenamento, siga o sistema.
  }
  return 'auto'
}

export function applyTheme(theme: Theme) {
  if (theme === 'auto') delete document.documentElement.dataset.theme
  else document.documentElement.dataset.theme = theme
}
