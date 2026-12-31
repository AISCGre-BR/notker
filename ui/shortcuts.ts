import type { Menu, MenuAction } from './actions'
import { fold } from './actions'

/** IDs do registro de ações, independentes do texto traduzido e da vista. */
export const shortcutDefaults: Record<string, string> = {
  'file.new': 'Ctrl+N', 'file.open': 'Ctrl+O', 'file.save': 'Ctrl+S',
  'file.saveAs': 'Ctrl+Shift+S', 'file.print': 'Ctrl+P',
  'lyrics.edit': 'Ctrl+L', 'notation.keyboard': 'Ctrl+K',
  'file.metadata': 'Ctrl+Shift+M', 'syllable.annotations': 'Ctrl+Shift+T',
  'edit.undo': 'Ctrl+Z', 'edit.redo': 'Ctrl+Shift+Z', 'edit.cut': 'Ctrl+X',
  'edit.copy': 'Ctrl+C', 'edit.paste': 'Ctrl+V', 'edit.duplicate': 'Ctrl+D',
  'edit.delete': 'Delete', 'select.all': 'Ctrl+A', 'note.up': '↑', 'note.down': '↓',
  'note.previous': '←', 'note.next': '→', 'select.extendLeft': 'Shift+←',
  'select.extendRight': 'Shift+→', 'lyrics.inline': 'F2',
  'note.insertAfter': 'Insert', 'notation.break': 'Ctrl+Enter',
  'settings.general': 'Ctrl+,', 'view.select': 'Esc', 'view.hand': 'H',
  'view.zoomIn': 'Ctrl++', 'view.zoomOut': 'Ctrl+-', 'view.zoomReset': 'Ctrl+0',
  'play.toggle': 'Espaço', 'help.search': 'Ctrl+Shift+P',
  'code.find': 'Ctrl+F', 'code.replace': 'Ctrl+H', 'code.format': 'Alt+Shift+F',
  'code.nextMatch': 'F3', 'code.previousMatch': 'Shift+F3',
}
export type Shortcuts = Record<string, string>
const legacyIds: Record<string, string> = {
  new: 'file.new', open: 'file.open', save: 'file.save', saveAs: 'file.saveAs',
  print: 'file.print', lyrics: 'lyrics.edit', keyboard: 'notation.keyboard',
  metadata: 'file.metadata', annotations: 'syllable.annotations',
}
const namedKeys: Record<string, string> = {
  ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→',
  Escape: 'Esc', ' ': 'Espaço',
}
export function shortcutChord(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey'>) {
  const { key, ctrlKey, metaKey, altKey, shiftKey } = event
  const base = namedKeys[key] ?? (/^[a-z0-9,=+\-]$/i.test(key) ? key.toUpperCase() : key)
  if (!/^(?:[A-Z0-9,=+\-]|[↑↓←→]|Espaço|Esc|Enter|Backspace|Delete|Insert|Home|End|PageUp|PageDown|F(?:[1-9]|1[0-2]))$/.test(base)) return ''
  return (ctrlKey || metaKey ? 'Ctrl+' : '') + (altKey ? 'Alt+' : '') +
    (shiftKey && base !== '+' ? 'Shift+' : '') + base
}
const validChord = /^(?:Ctrl\+)?(?:Alt\+)?(?:Shift\+)?(?:[A-Z0-9,=+\-]|[↑↓←→]|Espaço|Esc|Enter|Backspace|Delete|Insert|Home|End|PageUp|PageDown|F(?:[1-9]|1[0-2]))$/
const reserved = new Set(['Ctrl+Espaço', 'Shift+F10', 'Ctrl+Alt+Delete'])
const aliases: Record<string, [string, string]> = {
  'Ctrl+Y': ['edit.redo', 'Ctrl+Shift+Z'],
  'Backspace': ['edit.delete', 'Delete'],
  'Ctrl+=': ['view.zoomIn', 'Ctrl++'],
}
export function shortcutBindings(shortcuts: Shortcuts, id: string) {
  const binding = shortcuts[id]
  if (!binding) return []
  return [binding, ...Object.entries(aliases).filter(([, [action, original]]) => action === id && original === binding).map(([alias]) => alias)]
}
export function shortcutError(shortcuts: Shortcuts, action: string, chord: string) {
  if (!validChord.test(chord)) return 'Combinação de teclas não suportada.'
  if (reserved.has(chord) || (chord.endsWith('Esc') && action !== 'view.select')) return 'Este atalho está reservado para o editor.'
  const candidate = shortcutBindings({ [action]: chord }, action)
  if (Object.keys(shortcuts).some(id => id !== action && shortcutBindings(shortcuts, id).some(key => candidate.includes(key)))) return 'Este atalho já está em uso.'
  return ''
}
export function parseShortcuts(raw: string | null): Shortcuts {
  const next = { ...shortcutDefaults }
  try {
    const stored = JSON.parse(raw ?? '{}')
    if (!stored || typeof stored !== 'object') return next
    // Primeiro liberar os padrões alterados, para preservar trocas de teclas.
    const entries = Object.entries(stored).map(([key, value]) => [legacyIds[key] ?? key, value] as const)
      .filter(([id, chord]) => /^[a-z][\w-]*(?:\.[\w-]+)+$/.test(id) && typeof chord === 'string' && (chord === '' || validChord.test(chord)))
    const custom: Shortcuts = {}
    for (const [id, chord] of entries) {
      if (typeof chord === 'string' && (!chord || !shortcutError(custom, id, chord))) custom[id] = chord
    }
    // Preferências antigas podem usar uma combinação que só agora ganhou
    // padrão próprio (por exemplo Ctrl+Shift+P). A escolha do usuário vence.
    for (const [id, chord] of Object.entries(next)) {
      if (Object.hasOwn(custom, id)) delete next[id]
      else if (shortcutError(custom, id, chord)) next[id] = ''
    }
    Object.assign(next, custom)
  } catch { /* padrões */ }
  return next
}
export function readShortcuts(): Shortcuts {
  try { return parseShortcuts(localStorage.getItem('notker.shortcuts')) }
  catch { return { ...shortcutDefaults } }
}
export function isBindable(id: string) { return !id.startsWith('recent:') }
export function shortcutCatalog(menus: Menu[], query = '') {
  const words = fold(query).split(/\s+/).filter(Boolean)
  return menus.map(menu => ({
    label: menu.label,
    actions: menu.actions.filter(action => isBindable(action.id) && words.every(word =>
      fold([menu.label, action.label, action.keywords, action.shortcut, action.id].join(' ')).includes(word))),
  })).filter(menu => menu.actions.length)
}
export function findShortcut(actions: Map<string, MenuAction>, shortcuts: Shortcuts, chord: string) {
  if (!chord) return undefined
  return [...actions.values()].find(action => shortcutBindings(shortcuts, action.id).includes(chord))
}
