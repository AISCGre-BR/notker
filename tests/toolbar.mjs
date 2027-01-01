import assert from 'node:assert/strict'
import { build } from 'vite'
import { writeFileSync, mkdirSync, readFileSync } from 'node:fs'
mkdirSync('target/toolbar', { recursive: true })
writeFileSync('target/toolbar/entry.ts', [
  "export * from '../../ui/actions'",
  "export * from '../../ui/shortcuts'",
  "export * from '../../ui/preferences'",
  "export * from '../../ui/toolbar'",
  "export * from '../../ui/tour'",
].join('\n'))
await build({
  logLevel: 'error',
  build: {
    outDir: 'target/toolbar/dist',
    lib: { entry: 'target/toolbar/entry.ts', formats: ['es'], fileName: () => 'test.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
const mod = await import('../target/toolbar/dist/test.mjs')
const { indexActions, runAction, searchActions, parsePreferences, readPreferences, needsInitialSetup, changeInterfaceProfile, resolveToolbar, toolbarTabs, preferenceDefaults } = mod
let calls = 0
const action = { id: 'syllable.open', label: 'Abrir sílaba', keywords: 'melisma', run: () => calls++ }
const menu = { label: 'Editar', actions: [action] }
assert.equal(indexActions([menu]).get(action.id), action)
assert.throws(() => indexActions([{ ...menu, actions: [action, action] }]))
assert.throws(() => indexActions([{ ...menu, actions: [{ ...action, id: '' }] }]))
assert.equal(searchActions([menu], 'melisma')[0].action.id, action.id)
runAction(action)
runAction({ ...action, disabled: true })
assert.equal(calls, 1)
assert.equal(indexActions([{ ...menu, actions: [{ ...action, label: 'Open syllable' }] }]).get(action.id).label, 'Open syllable')
assert.equal(searchActions([{ ...menu, actions: [{ ...action, disabled: true }] }], 'melisma').length, 1)

const { shortcutDefaults, shortcutChord, shortcutError, shortcutCatalog, findShortcut, parseShortcuts } = mod
const chord = key => shortcutChord({ key, ctrlKey:false, metaKey:false, altKey:false, shiftKey:false })
assert.equal(chord('h'), 'H')
assert.equal(chord('ArrowUp'), '↑')
assert.equal(shortcutDefaults['view.hand'], 'H')
const arbitrary = { id: 'maestro.panel', label: 'Marcações do maestro', disabled: true, run: () => {} }
const allActions = [{ label: 'Exibir', actions: [arbitrary, { ...action, id: 'recent:/tmp/a.gabc' }] }]
assert.equal(shortcutCatalog(allActions, 'marcacoes')[0].actions[0].id, arbitrary.id)
assert.equal(shortcutCatalog(allActions)[0].actions.length, 1)
assert.equal(shortcutError(shortcutDefaults, arbitrary.id, 'H'), 'Este atalho já está em uso.')
assert.equal(shortcutError(shortcutDefaults, arbitrary.id, 'F8'), '')
assert.equal(findShortcut(indexActions(allActions), { ...shortcutDefaults, [arbitrary.id]:'F8' }, 'F8'), arbitrary)
const legacy = parseShortcuts(JSON.stringify({ save:'Alt+S', metadata:'Ctrl+Shift+P' }))
assert.equal(legacy['file.save'], 'Alt+S')
assert.equal(legacy['file.metadata'], 'Ctrl+Shift+P')
assert.equal(legacy['help.search'], '')
assert.equal(legacy['view.hand'], 'H')
const customized = { ...shortcutDefaults, 'file.save':'', 'maestro.panel':'Ctrl+S', 'view.hand':'F8' }
assert.deepEqual(parseShortcuts(JSON.stringify(customized)), customized)

assert.deepEqual(parsePreferences(null), preferenceDefaults)
assert.equal(parsePreferences(null).sidebar, true)
assert.equal(parsePreferences(null).embedSource, false)
assert.equal(parsePreferences(null).includeAuthor, false)
assert.equal(parsePreferences(null).scoreFolder, '')
for (const sidebar of [false, true]) {
  const old = parsePreferences(JSON.stringify({ sidebar, tempo: 120, author: 'A' }))
  assert.equal(old.interfaceProfile, 'advanced')
  assert.equal(old.sidebar, sidebar)
  assert.equal(old.tempo, 120)
  assert.equal(old.author, 'A')
  assert.equal(old.includeAuthor, true)
  assert.equal(old.displayName, '')
  assert.equal(old.embedSource, false)
  assert.equal(old.checkUpdates, true)
  assert.equal(old.autoSave, false)
}
assert.equal(parsePreferences('{}').sidebar, false)
assert.equal(parsePreferences('{"author":"A","includeAuthor":false,"embedSource":false}').includeAuthor,false)
assert.equal(parsePreferences('{"embedSource":false}').embedSource,false)
assert.equal(parsePreferences('{"scoreFolder":"/tmp/Notker"}').scoreFolder,'/tmp/Notker')
assert.equal(parsePreferences('{"interfaceProfile":"bad","tempo":151}').tempo, 151)
assert.deepEqual(parsePreferences('broken'), preferenceDefaults)
assert.equal(parsePreferences('{"displayName":"  Cantor  ","author":"Autor","embedSource":true}').displayName,'Cantor')
assert.equal(parsePreferences('{"displayName":42,"embedSource":true}').displayName,'')
assert.equal(parsePreferences('{"author":"Autor","embedSource":true}').embedSource,true)
assert.equal(parsePreferences('{"checkUpdates":false}').checkUpdates,false)
assert.equal(parsePreferences('{"checkUpdates":"false"}').checkUpdates,true)
assert.equal(parsePreferences('{"autoSave":true}').autoSave,true)
assert.equal(parsePreferences('{"autoSave":"true"}').autoSave,false)
assert.deepEqual(parsePreferences('null'), preferenceDefaults)
assert.deepEqual(readPreferences(), preferenceDefaults)
for (const [saved, tour, first] of [[null, null, true], ['broken', null, true], ['null', null, true], ['{}', null, false], ['{"sidebar":false}', null, false], [null, 'visto', false]]) {
  globalThis.localStorage = { getItem: key => key === 'notker.preferences' ? saved : tour }
  assert.equal(needsInitialSetup(), first, String(saved))
}
delete globalThis.localStorage

const stored = { ...preferenceDefaults, sidebar: false, toolbarCollapsed: true }
assert.deepEqual(parsePreferences(JSON.stringify(stored)), stored)
assert.equal(changeInterfaceProfile(stored, 'beginner'), stored)
assert.deepEqual(changeInterfaceProfile(stored, 'advanced'), { ...stored, interfaceProfile: 'advanced' })
assert.equal(changeInterfaceProfile({ ...stored, interfaceProfile: 'advanced' }, 'beginner').sidebar, true)
const ids = new Set(toolbarTabs.flatMap(tab => tab.groups.flatMap(group => group.actions)))
assert(!ids.has('play.rhythm'))
assert(!ids.has('play.chords'))
assert.equal(mod.enhancedPlaybackReady, false)
assert.equal(mod.rhythmicInterpretationReady, false)
assert.equal(parsePreferences('{"rhythm":true}').rhythm, true)
assert.equal(parsePreferences('{}').chordVolume, 100)
assert.equal(parsePreferences('{"chordVolume":0}').chordVolume, 0)
assert.equal(parsePreferences('{"chordVolume":125}').chordVolume, 125)
assert.equal(parsePreferences('{"chordVolume":250}').chordVolume, 200)
assert.equal(parsePreferences('{"chordVolume":-1}').chordVolume, 0)
assert.equal(parsePreferences('{}').playChords, true)
assert.equal(parsePreferences('{"playChords":true}').playChords, true)
assert.equal(parsePreferences('{"playChords":"true"}').playChords, true)
assert.equal(parsePreferences('{"playChords":false}').playChords, false)
const index = new Map([...ids].map(id => [id, { ...action, id }]))
const resolved = resolveToolbar(index)
assert.equal(resolved.length, 8)
assert(resolved.every(tab => tab.groups.every(group => group.items.length && group.items.every(item => item.action.id === item.id))))
// No perfil avançado, os comandos da mesma categoria são identificados só pelo ícone.
for (const tab of resolved) {
  const items = tab.groups.flatMap(group => group.items)
  assert.equal(new Set(items.map(item => item.icon)).size, items.length, tab.label)
}
assert.throws(() => resolveToolbar(new Map()))
assert.throws(() => resolveToolbar(index, [{ id: 'home', label: 'Início', groups: [{ label: 'A', actions: ['file.new', 'file.new'] }] }]))
const catalog = JSON.parse(readFileSync('ui/languages.json', 'utf8'))
for (const tab of resolved) {
  assert(catalog[tab.label]?.every(Boolean), tab.label)
  for (const group of tab.groups) {
    assert(catalog[group.label]?.every(Boolean), group.label)
    for (const item of group.items)
      if (item.short) assert(catalog[item.short]?.every(Boolean), item.short)
  }
}
for (const step of mod.tourSteps) {
  assert(catalog[step.title]?.every(Boolean), step.title)
  assert(catalog[step.text]?.every(Boolean), step.text)
  if (step.tab) assert(resolved.some(tab => tab.id === step.tab), step.tab)
}
for (const label of ['Passo {current} de {total}', 'Começar a usar', 'Sair do tour', 'Avançar', 'Voltar'])
  assert(catalog[label]?.every(Boolean), label)
console.log('Registro de comandos, oito abas e migração dos perfis OK.')
