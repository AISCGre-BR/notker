export const shortcutDefaults = {
  new: 'Ctrl+N',
  open: 'Ctrl+O',
  save: 'Ctrl+S',
  saveAs: 'Ctrl+Shift+S',
  print: 'Ctrl+P',
  lyrics: 'Ctrl+L',
  keyboard: 'Ctrl+K',
  metadata: 'Ctrl+Shift+M',
  annotations: 'Ctrl+Shift+T',
}
export type ShortcutAction = keyof typeof shortcutDefaults
export type Shortcuts = Record<ShortcutAction, string>
export const shortcutLabels: Record<ShortcutAction, string> = {
  new: 'Nova partitura',
  open: 'Abrir',
  save: 'Salvar',
  saveAs: 'Salvar como',
  print: 'Impressão',
  lyrics: 'Editar letra',
  keyboard: 'Entrada por teclado',
  metadata: 'Metadados',
  annotations: 'Anotações da sílaba',
}
const reserved = new Set([
  'Ctrl+A',
  'Ctrl+C',
  'Ctrl+X',
  'Ctrl+V',
  'Ctrl+D',
  'Ctrl+Z',
  'Ctrl+Shift+Z',
  'Ctrl+Y',
  'Ctrl+F',
  'Ctrl+H',
])
export function shortcutChord(
  event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>,
) {
  const { key, ctrlKey, metaKey, altKey, shiftKey } = event
  if (!(ctrlKey || metaKey || altKey) || !/^[a-z]$/i.test(key)) return ''
  return (
    (ctrlKey || metaKey ? 'Ctrl+' : '') +
    (altKey ? 'Alt+' : '') +
    (shiftKey ? 'Shift+' : '') +
    key.toUpperCase()
  )
}
export function shortcutError(shortcuts: Shortcuts, action: ShortcutAction, chord: string) {
  if (!/^(?:Ctrl\+)?(?:Alt\+)?(?:Shift\+)?[A-Z]$/.test(chord) || !/Ctrl\+|Alt\+/.test(chord))
    return 'Use Ctrl ou Alt e uma letra.'
  if (reserved.has(chord)) return 'Este atalho está reservado para o editor.'
  if (Object.entries(shortcuts).some(([k, v]) => k !== action && v === chord))
    return 'Este atalho já está em uso.'
  return ''
}
export function readShortcuts(): Shortcuts {
  try {
    const stored = JSON.parse(localStorage.getItem('notker.shortcuts') ?? '{}')
    const next = { ...shortcutDefaults }
    for (const key of Object.keys(next) as ShortcutAction[])
      if (typeof stored[key] === 'string') next[key] = stored[key]
    if (Object.entries(next).every(([k, v]) => !shortcutError(next, k as ShortcutAction, v)))
      return next
  } catch {
    /* padrões */
  }
  return { ...shortcutDefaults }
}
