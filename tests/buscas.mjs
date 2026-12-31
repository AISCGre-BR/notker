// Monta a janela do GregoBase sem navegador e confere a lista de últimas buscas.
import assert from 'node:assert/strict'
import { build } from 'vite'
import { createRenderer, markRaw, nextTick } from 'vue'

const dir = 'target/buscas'
await build({
  logLevel: 'error',
  build: {
    outDir: dir,
    lib: {
      entry: { dialog: 'ui/GregoBaseSearch.vue', searches: 'ui/searches.ts' },
      formats: ['es'],
      fileName: (_, name) => name + '.mjs',
    },
    rollupOptions: { external: ['vue'] },
  },
})
const stored = new Map([['notker.searches', '[{"query":"kyrie","mode":""},{"query":7},null]']])
globalThis.localStorage = {
  getItem: (key) => stored.get(key) ?? null,
  setItem: (key, value) => stored.set(key, value),
}
const saved = () =>
  JSON.parse(stored.get('notker.searches')).map((s) => s.query + (s.mode && '/' + s.mode))
const { addSearch, searches } = await import(`../${dir}/searches.mjs`)
// O que não se lê é ignorado.
assert.deepEqual(searches.value, [{ query: 'kyrie', mode: '' }])

const s = (query, mode = '') => ({ query, mode })
const add = (...items) => items.reduce(addSearch, []).map((i) => i.query + (i.mode && '/' + i.mode))
assert.deepEqual(add(s('puer'), s('Kyrie'), s(' puer ')), ['puer', 'Kyrie'])
assert.deepEqual(add(s('pu'), s('puer  natus')), ['puer natus'])
assert.deepEqual(add(s('puer'), s('puer', '7')), ['puer/7', 'puer'])
assert.deepEqual(add(s('', '3'), s('gloria', '3')), ['gloria/3', '/3'])
assert.deepEqual(add(s('  ')), [])
assert.equal(add(...'abcdefghij'.split('').map((c) => s(c))).length, 8)

globalThis.Document = globalThis.ShadowRoot = class {}
globalThis.document = {}
globalThis.window = new EventTarget()
const asked = []
let filters
window.__TAURI_INTERNALS__ = {
  async invoke(_, { query, mode, usage, notation }) {
    filters = { usage, notation }
    asked.push(query + '/' + mode)
    const total = (query || mode) && query !== 'xyz' ? 1 : 0
    return { date: '2026-12-29', warning: null, total, hits: [] }
  },
}
// O relógio só anda quando o teste manda.
const timers = new Map()
let next = 0
globalThis.setTimeout = (run, ms) => (timers.set(++next, [run, ms]), next)
globalThis.clearTimeout = (id) => timers.delete(id)
const elapse = async (ms) => {
  for (const [id, [run, wait]] of [...timers])
    if (wait === ms) {
      timers.delete(id)
      run()
    }
  await tick()
}
const tick = async () => {
  for (let i = 0; i < 3; i++) await new Promise((done) => setImmediate(done))
  await nextTick()
}
const node = (type) =>
  markRaw({
    type,
    attrs: {},
    children: [],
    options: [],
    focus() {},
    addEventListener() {},
    getRootNode: () => ({}),
  })
const text = (value) => Object.assign(node('text'), { text: value })
const { createApp } = createRenderer({
  createElement: node,
  createText: text,
  createComment: () => node('comment'),
  parentNode: (n) => n.parent,
  nextSibling: (n) => n.parent?.children[n.parent.children.indexOf(n) + 1],
  setText: (n, t) => (n.text = t),
  setElementText: (n, t) => (n.text = t),
  insert(n, p, a) {
    n.parent = p
    p.children.splice(a ? p.children.indexOf(a) : p.children.length, 0, n)
  },
  remove: (n) => n.parent.children.splice(n.parent.children.indexOf(n), 1),
  patchProp: (n, key, _, value) => (n.attrs[key] = value),
})
const { default: Dialog } = await import(`../${dir}/dialog.mjs`)
let root, app
async function open() {
  root = node('root')
  app = createApp(Dialog, { busy: false, notice: '' })
  app.mount(root)
  await tick()
}
const all = (test, n = root) => [
  ...(test(n) ? [n] : []),
  ...n.children.flatMap((c) => all(test, c)),
]
const dump = (n) => (n.text ?? '') + n.children.map(dump).join('')
const past = () => all((n) => n.attrs.class?.includes('past'))
const type = async (value) => {
  all((n) => n.type === 'input' && n.attrs.class === 'sc-input')[0].attrs['onUpdate:modelValue'](
    value,
  )
  await tick()
  await elapse(250)
}

await open()
const cleaning = () => all(n => n.type === 'details' && n.attrs.class === 'clean')[0]
assert(Object.hasOwn(cleaning().attrs, 'open'))
const quick = (label) => all(n => n.type === 'button' && dump(n).trim() === label)[0]
quick('Como na edição Vaticana').attrs.onClick()
await tick()
const selected = () => all(n => n.type === 'input' && n.attrs.type === 'checkbox' && n.attrs.checked)
assert.equal(selected().length, 4) // Os três sinais rítmicos e as alturas dos episemas.
quick('Desmarcar tudo').attrs.onClick()
await tick()
assert.equal(selected().length, 0)
assert.deepEqual(past().map(dump), ['kyrie'])
// Com texto, os resultados ocupam o lugar da lista. A pausa guarda a busca.
await type('puer')
assert.equal(past().length, 0)
assert(!stored.get('notker.searches').includes('puer'))
await elapse(2000)
assert.deepEqual(saved(), ['puer', 'kyrie'])
// Sem resultados, nada é guardado.
await type('xyz')
await elapse(2000)
assert.deepEqual(saved(), ['puer', 'kyrie'])
// Fechar antes da pausa também guarda.
await type('gloria')
app.unmount()
assert.deepEqual(saved(), ['gloria', 'puer', 'kyrie'])
// Um clique repete a busca, com o modo.
searches.value = []
stored.set('notker.searches', '[]')
await open()
assert(Object.hasOwn(cleaning().attrs, 'open'))
await type('')
const before = asked.length
await type('puer')
all((n) => n.attrs['aria-label'] === 'Modo')[0].attrs['onUpdate:modelValue']('7')
await tick()
await elapse(2000)
assert.equal(saved()[0], 'puer/7')
all((n) => n.attrs['aria-label'] === 'Modo')[0].attrs['onUpdate:modelValue']('')
await type('')
assert.equal(dump(past()[0]), 'puer · modo 7')
past()[0].attrs.onClick()
await tick()
assert.equal(asked.at(-1), 'puer/7')
assert(asked.length > before)
// Limpar esquece tudo.
all((n) => n.attrs['aria-label'] === 'Modo')[0].attrs['onUpdate:modelValue']('')
await type('')
all((n) => n.type === 'button' && dump(n) === 'Limpar')[0].attrs.onClick()
await tick()
assert.deepEqual([saved(), past().length], [[], 0])
const usage = all(n => n.attrs['aria-label'] === 'Tipo de canto')[0]
const notation = all(n => n.attrs['aria-label'] === 'Notação')[0]
usage.attrs['onUpdate:modelValue']('Hymnus')
notation.attrs['onUpdate:modelValue']('nabc')
await tick()
assert.deepEqual(filters, { usage: 'Hymnus', notation: 'nabc' })
console.log('Últimas buscas do GregoBase: guardar, repetir e limpar verificados.')
