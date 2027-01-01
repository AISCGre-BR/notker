// Monte o editor Vue sem janela. Use a projeção real do Rust e simule a
// ponte Tauri, a captura do ponteiro, a transformação SVG e a saída de áudio.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { build } from 'vite'
import { createRenderer, markRaw, nextTick, ref, shallowRef } from 'vue'

const dir = 'target/drag'
await build({
  logLevel: 'error',
  build: {
    outDir: dir,
    lib: { entry: 'ui/App.vue', formats: ['es'], fileName: () => 'app.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
await build({
  logLevel: 'error',
  build: {
    outDir: dir,
    emptyOutDir: false,
    lib: { entry: 'ui/usePlayback.ts', formats: ['es'], fileName: () => 'playback.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
await build({
  logLevel: 'error',
  build: {
    outDir: dir,
    emptyOutDir: false,
    lib: { entry: 'ui/useExperimentalPlayback.ts', formats: ['es'], fileName: () => 'experimental-playback.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
const files = ['h', 'i', 'f', 'l'].map((letter) => {
  const path = dir + '/' + letter + '.gabc'
  writeFileSync(path, '%%\n(c4) stel(g_' + letter + '_g)la(j) (::)')
  return path
})
const labPath = 'examples/edicao-02.gabc'
const insertedPath = dir + '/virga.gabc'
writeFileSync(insertedPath, readFileSync(labPath, 'utf8').replace('Ky(gh)', 'Ky(ggvh)'))
const barredPath = dir + '/barras.gabc'
writeFileSync(barredPath, '%%\n(c4) A(g,h) (::)')
const brokenPath = dir + '/quebra.gabc'
writeFileSync(brokenPath, '%%\n(c4) A(g) (,) B(hz) C(g) (::)')
// Exercício original: estados sucessivos da criação, projetados pelo Rust.
const freshSources = [
  'name: Sem título;\n%%\n(c4) A(g) (::)\n',
  'name: Sem título;\n%%\n(c4) Ky(g)ri(g)e(g) (::)\n',
  'name: Sem título;\n%%\n(c4) Ky(gh)ri(g)e(g) (::)\n',
  'name: Sem título;\n%%\n(c4) Ky(gvh)ri(g)e(g) (::)\n',
]
const freshPaths = freshSources.map((text, i) => {
  const path = dir + '/criacao-' + i + '.gabc'
  writeFileSync(path, text)
  return path
})
const playbackPath = dir + '/cifras-audio.gabc'
writeFileSync(playbackPath, String.raw`%%
(c4) A(g) B<alt>\NotkerCifra{C/E}</alt>(gh[alt:\NotkerCifra{G7$(♭9$)}]/ij) (:) C(h.) D<alt>\NotkerCifra{Calt}</alt>(g) E(g) F<alt>\NotkerCifra{Dm}</alt>(h) (::)
`)
const sources = [
  ...files,
  'examples/glifos.gabc',
  labPath,
  insertedPath,
  barredPath,
  brokenPath,
  'examples/quilisma-porrectus.gabc',
  ...freshPaths,
  'examples/edicao-07-nabc.gabc',
  playbackPath,
  'examples/edicao-02-nabc.gabc',
]
const pages = execFileSync(
  'cargo',
  ['run', '-q', '-p', 'notker-desktop', '--example', 'visual', '--', '--positions', ...sources],
  { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] },
)
  .trim()
  .split('\n')
  .map((line) => JSON.parse(line))

const [original, up, down, ledger, study, lab, inserted, barred, lines, bass, emptyScore, startedScore, addedScore, shapedScore, aligned, playbackScore, nabc] = pages.map(
  ([page]) => page,
)
const positions = new Map(sources.map((path, i) => [readFileSync(path, 'utf8'), pages[i][1]]))
const edits = [],
  tones = [],
  previews = []
const view = (page) => ({ pages: [page], dirty: page !== original, canUndo: page !== original })
const commands = []
let opened = study
let openedProject = false
let projectConversions = 0
let savedBookletEntries
// Sem resposta, o app começa no editor; null leva à tela inicial.
let incomingFile
let source = readFileSync(insertedPath, 'utf8')
let delayCode
const codeEdits = []
let late
let folderChoice = "/tmp/Partituras"
let saveError
let savedName = 'salvo.gabc'
// O que a pessoa responde quando sai de uma peça com mudanças.
let answer = 'discard'
const asked = []
const modernCalls = []
globalThis.HTMLSelectElement = class {}
globalThis.HTMLInputElement = class {}
globalThis.HTMLTextAreaElement = class {}
globalThis.requestAnimationFrame = () => 1
globalThis.cancelAnimationFrame = () => {}
globalThis.HTMLElement = class {}
globalThis.window = Object.assign(new EventTarget(), { innerWidth: 1400, innerHeight: 900 })
const nativeCallbacks = new Map()
const nativeEvents = new Map()
let nativeCallbackId = 0
window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener(event, id) {
  nativeEvents.get(event)?.delete(id)
  nativeCallbacks.delete(id)
} }
window.__TAURI_INTERNALS__ = {
  metadata: { currentWindow: { label: 'main' } },
  transformCallback: fn => { nativeCallbacks.set(++nativeCallbackId, fn); return nativeCallbackId },
  async invoke(command, args) {
    switch (command) {
      case 'plugin:event|listen': {
        const listeners = nativeEvents.get(args.event) ?? new Map()
        listeners.set(args.handler, nativeCallbacks.get(args.handler))
        nativeEvents.set(args.event, listeners)
        return args.handler
      }
      case 'default_score_folder':
        return '/tmp/Documentos/Notker'
      case 'choose_score_folder':
        return folderChoice
      case 'check_updates':
        return { currentVersion: '0.3.1', available: null }
      case 'print_files':
        return [
          { page: original, source: readFileSync(files[0], 'utf8') },
          { page: lab, source: readFileSync(labPath, 'utf8') },
        ]
      case 'incoming_file':
        return incomingFile
      case 'start_document':
        return view(original)
      case 'gabc_source':
        return [source, false, positions.get(source)]
      case 'apply_gabc':
        codeEdits.push(args)
        if (args.text.endsWith('(')) throw "linha 2, coluna 4: grupo musical sem ')'"
        if (args.text.endsWith('slow'))
          await new Promise((resolve) => {
            delayCode = resolve
          })
        source = args.text
        return [
          view({ ...lab }),
          positions.get(source) ?? positions.get(readFileSync(labPath, 'utf8')),
        ]
      case 'modern_score':
        modernCalls.push(args)
        return ['<svg></svg>']
      case 'preview_step':
        previews.push(args)
        if (args.delta === 4) return ledger.groups[args.group]
        if (args.delta === 2)
          return new Promise((resolve) => {
            late = resolve
          })
        return (args.delta === 1 ? up : down).groups[args.group]
      case 'edit_note':
        source = readFileSync(files[1], 'utf8')
        edits.push(args)
        return view(up)
      case 'insert_note':
        commands.push(args)
        return [view(inserted), 1]
      case 'history':
        source = readFileSync(files[args.redo ? 1 : 0], 'utf8')
        return { ...view(args.redo ? up : original), canRedo: !args.redo }
      case 'edit_passage':
        commands.push(args)
        return [view(study), args.first, args.last]
      case 'change_score':
      case 'erase_elements':
      case 'set_lyrics':
      case 'set_metadata': {
        commands.push(args)
        if (['replaceDivision', 'replaceSign'].includes(args.operation?.type)) {
          const { group, ordinal, sign } = args.operation
          const page = structuredClone(opened)
          const controls = page.groups[group].symbols.filter(s => ['clef','break','division','accidental','custos'].includes(s.kind))
          const control = controls[ordinal]
          if (control.kind === 'clef') {
            const match = /^([cf])(b?)([1-5])$/.exec(sign)
            assert(match)
            Object.assign(control, {key:match[1],flat:!!match[2],line:Number(match[3])})
          } else if (control.kind === 'break') {
            Object.assign(control, {ragged:sign.startsWith('Z'),custos:sign.endsWith('+')?true:sign.endsWith('-')?false:null})
          } else if (control.kind === 'accidental') {
            Object.assign(control, {position:sign[0],sign:sign.slice(1)})
          } else {
            assert.equal(control.kind, 'division')
            control.sign = sign
          }
          opened = page
          return view(page)
        }
        // A tradução gravada volta na partitura, como no Rust.
        if (args.changes?.some((c) => c.lyric?.endsWith(']'))) {
          const page = structuredClone(study)
          for (const { group, lyric } of args.changes) page.groups[group].lyric = lyric
          return view(page)
        }
        // Só o estilo guardado na partitura muda o que a folha mostra aqui.
        const style = (args.changes ?? args.headers)?.find((h) => h.name === 'notker-style' && h.value)
        return view(style ? { ...study, headers: [...(study.headers ?? []), ['notker-style', style.value]] } : study)
      }
      case 'project_booklet':
        savedBookletEntries = args.entries.map((entry,i)=>entry??savedBookletEntries?.[i]??[])
        return { ...view(lines), dirty:true, pages:[lines,lab], project:[['Missa',2]],
          booklet: savedBookletEntries.map(blocks=>({blocks,active:true})) }
      case 'project_change':
        assert.equal(args.operation.type, 'convert')
        projectConversions++
        return { ...view(original), project: [['Missa', 1]] }
      case 'open_file':
        if (openedProject) return { name: 'missa.notker', format: 'notker', view: { ...view(lines), pages: [lines, lab], project: [['Missa', 2]] } }
        return { name: opened.title + '.gabc', format: 'gabc', view: view(opened) }
      case 'save_score':
        if (saveError) throw saveError
        commands.push(args)
        return savedName && { name: savedName, count: 1 }
      case 'confirm_discard':
        asked.push(args)
        return answer
    }
  },
}
globalThis.AudioContext = class {
  currentTime = 0
  resume() {}
  createGain() {
    return { connect() {}, gain: { setValueAtTime() {}, linearRampToValueAtTime() {} } }
  }
  createOscillator() {
    return {
      frequency: { setValueAtTime() {}, linearRampToValueAtTime() {} },
      connect(v) {
        return v
      },
      start() {
        tones.push(this.frequency.value)
      },
      stop() {},
    }
  }
}
globalThis.Document = class {}
globalThis.ShadowRoot = class {}
globalThis.document = {
  createElement: () => ({
    getContext: () => ({ measureText: (t) => ({ width: t.length * 500 }) }),
  }),
}
let scale = 920 / 7400
globalThis.DOMPoint = class {
  constructor(x, y) {
    this.x = x
    this.y = y
  }
  matrixTransform(m) {
    return { x: (this.x - 93) / m, y: (this.y + 44) / m }
  }
}
let capture
const descend = (n, test) => [...(test(n) ? [n] : []), ...n.children.flatMap((c) => descend(c, test))]
function node(type) {
  return markRaw({
    type,
    attrs: {},
    children: [],
    setAttribute(name, value) {
      this.attrs[name] = value
    },
    style: {
      setProperty(name, value) { this[name] = value },
      removeProperty(name) { delete this[name] },
    },
    clientWidth: 920,
    getRootNode: () => document,
    setSelectionRange(start, end) {
      this.selectionStart = start
      this.selectionEnd = end
    },
    scrollTop: 0,
    focus() {},
    click() {},
    blur() {
      if (document.activeElement === this) document.activeElement = null
    },
    select() {},
    options: [],
    addEventListener(name, handler) {
      if (type === 'select' && name === 'change') this.change = handler
    },
    get tagName() {
      return type
    },
    getAttribute(name) {
      return this.attrs[name] ?? null
    },
    setAttribute(name, value) { this.attrs[name] = value },
    removeAttribute(name) { delete this.attrs[name] },
    querySelector(selector) {
      const names = selector.match(/(?<=\.)[\w-]+/g) ?? []
      return this.children.map((c) => descend(c, (n) =>
        n.attrs.class?.split?.(' ').some((c) => names.includes(c)))[0]).find(Boolean) ?? null
    },
    querySelectorAll(selector) {
      return descend(this, (n) => n.attrs[selector.slice(1, -1)] !== undefined)
    },
    // Só o necessário para o retângulo de seleção: as posições dos grupos e as áreas de clique.
    getBoundingClientRect() {
      const { x = 0, y = 0, width = 40, height = 40 } = this.attrs
      let [left, right, top] = [+x, +x + +width, type === 'text' ? y - height : +y]
      const tall = +height
      for (let n = this; n && n.attrs.class?.split(' ')[0] !== 'sheet'; n = n.parent) {
        const [dx, dy = 0, stretch = 1] = n.attrs.transform?.match(/-?[\d.]+/g)?.map(Number) ?? [0]
        left = left * stretch + dx
        right = right * stretch + dx
        top += dy
      }
      return {
        left: 93 + scale * left,
        right: 93 + scale * right,
        top: -44 + scale * top,
        bottom: -44 + scale * (top + tall),
        width: scale * +width, height: scale * tall,
      }
    },
    closest: () => null,
    scrollTo() {},
    dispatchEvent() {},
    scrollBy() {},
    scrollIntoView() {},
    contains(other) {
      for (let n = other; n; n = n.parent) if (n === this) return true
      return false
    },
    getScreenCTM: () => ({ a: scale, d: scale, inverse: () => scale }),
    setPointerCapture(id) {
      capture = id
    },
    hasPointerCapture: (id) => id === capture,
    releasePointerCapture() {
      capture = undefined
    },
  })
}
const body = node('body')
const renderer = createRenderer({
  querySelector: (selector) => (selector === 'body' ? body : selector === '#app' ? root : null),
  insertStaticContent(content, parent, anchor) {
    const child = node('static')
    child.parent = parent
    child.text = content
    parent.children.splice(
      anchor ? parent.children.indexOf(anchor) : parent.children.length,
      0,
      child,
    )
    return [child, child]
  },
  createElement: (tag) => Object.assign(node(tag), {domKind:1}),
  createText: (text) => Object.assign(node(text), {domKind:3}),
  createComment: (text) => Object.assign(node(text), {domKind:8}),
  parentNode: (n) => n.parent,
  nextSibling: (n) => n.parent?.children[n.parent.children.indexOf(n) + 1],
  setText: (n, t) => (n.text = t),
  setElementText: (n, t) => (n.text = t),
  insert(n, p, a) {
    n.parent = p
    p.children.splice(a ? p.children.indexOf(a) : p.children.length, 0, n)
  },
  remove: (n) => n.parent.children.splice(n.parent.children.indexOf(n), 1),
  patchProp: (n, key, old, v) => (n.attrs[key] = v),
})
globalThis.localStorage = {
  getItem: key => key === 'notker.preferences' ? JSON.stringify({ interfaceProfile: 'beginner' }) : null,
  setItem() {},
}
const { default: App } = await import('../target/drag/app.mjs')
const root = node('root')
const app = renderer.createApp(App)
app.mount(root)
const tick = async () => {
  await new Promise((resolve) => setImmediate(resolve))
  await nextTick()
}
await tick()
function find(test, n = root) {
  if (test(n.attrs, n)) return n
  for (const c of n.children) {
    const found = find(test, c)
    if (found) return found
  }
}
const byClass = (name) => find((a) => a.class?.split(' ').includes(name))
const action = (title) => find((a, n) => n.type === 'button' && a.title?.startsWith(title) && !a['data-toolbar-tab']).attrs.onClick()
const tabAction = async (id) => {
  const button = find(a => a['data-toolbar-tab'] === id)
  assert(button, id)
  button.attrs.onClick()
  await tick()
}
const openFile = () => key('o', { ctrlKey: true })
const ribbonAction = (id) => find((a, n) => n.type === 'button' && a['data-action-id'] === id, byClass('toolbar-groups'))
const sheet = byClass('sheet')
function point(index) {
  const glyph = find((a) => a['data-note'] === index).parent
  const col = glyph.parent
  const coords = (n) => n.attrs.transform.match(/-?[\d.]+/g).map(Number)
  const [x, y] = coords(glyph)
  const [left, , stretch] = coords(col)
  const [, top] = coords(col.parent)
  return { clientX: 93 + scale * (left + x * stretch), clientY: -44 + scale * (top + y) }
}
function fire(type, p, steps = 0, extra = {}) {
  const handler = byClass('sheet').attrs['on' + type]
  // Na navegação a folha não registra ouvintes de ponteiro: nada acontece.
  if (!handler) return assert(byClass('viewing'), 'folha de edição sem ' + type)
  handler({
    target: sheet,
    pointerId: 7,
    button: 0,
    isPrimary: true,
    preventDefault() {},
    ...p,
    clientY: p.clientY - steps * 50 * scale,
    ...extra,
  })
}
// A barra não repete o que o teclado e os menus já fazem. O código sozinho fica no menu Exibir.
for (const gone of [
  'Abrir', 'Salvar', 'Imprimir ou gerar PDF', 'Comentar a sílaba', 'Texto acima da pauta', 'Abrir sílaba',
  'Código', 'Inspecionar', 'Adicionar nota', 'Subir nota', 'Descer nota', 'Excluir seleção',
  'Título e dados da peça', 'Tradução da peça', 'Editar texto',
])
  assert(!find((a) => a['aria-label'] === gone, byClass('sc-toolbar')), gone)
const order = []
find((a, n) => {
  if (n.type === 'button' && a['aria-label']) order.push(a['aria-label'])
})
assert.deepEqual(order.filter((name) => ['Partitura', 'Dividido', 'Texto', 'Moderna'].includes(name)), ['Partitura', 'Dividido', 'Texto', 'Moderna'])
assert(order.indexOf('Entrada por teclado') < order.indexOf('Selecionar'))
assert(order.indexOf('Selecionar') < order.indexOf('Voltar ao início'))
async function menuItem(menu, item) {
  const text = (n) => (n.text ?? '') + n.children.map((c) => c.type + text(c)).join('')
  const button = (label) => find((a, n) => n.type === 'button' && text(n).includes(label), byClass('menubar'))
  button(menu).attrs.onClick({ detail: 1 })
  await tick()
  button(item).attrs.onClick()
  await tick()
}
const viewCode = () => menuItem('Exibir', 'Código')
const openTitle = () => menuItem('Arquivo', 'Título e dados')
const p = point(1)
// O perfil iniciante começa expandido. A faixa categoria não altera a vista nem a ferramenta.
assert(!byClass('rail'))
assert(byClass('context-toolbar'))
await tabAction('edit')
// A aba Editar precisa acompanhar inclusive os comandos novos do menu.
const editMenu = find((a, n) => a['aria-haspopup'] === 'menu' && n.text === 'Editar', byClass('menubar'))
editMenu.attrs.onClick({ detail: 1 })
await tick()
const editLabels = []
find((a, n) => {
  if (a.class === 'sc-menu__item') editLabels.push(n.children[1].text)
}, byClass('menubar'))
assert(editLabels.length)
for (const label of editLabels)
  assert(find(a => a.title?.startsWith(label) && a['data-action-id'], byClass('toolbar-groups')), label)
editMenu.attrs.onClick({ detail: 1 })
await tick()
assert.equal(byClass('toolbar-action').attrs['data-action-id'], 'edit.clean')
await ribbonAction('edit.clean').attrs.onClick()
await tick()
assert(find(a => a.id === 'clean-title'))
find((a, n) => n.type === 'button' && n.text === 'Cancelar', byClass('wide-dialog')).attrs.onClick()
await tick()
assert(!find(a => a.id === 'clean-title'))
find(a => a['data-action-id'] === 'help.search').attrs.onClick()
await tick()
const queryInput = find(a => a.role === 'combobox', byClass('palette'))
for (const query of ['retirar episemas', 'tornar edição vaticana']) {
  queryInput.attrs['onUpdate:modelValue'](query)
  await tick()
  const result = find(a => a.role === 'option', byClass('palette'))
  assert(result.children.some(n => n.text?.startsWith('Retirar sinais')), query)
}
byClass('palette').attrs.onKeydown({ key: 'Escape', preventDefault() {}, stopPropagation() {} })
await tick()
await tabAction('notation')
assert(ribbonAction('notation.insert'))
for (const id of ['note.insertAfter', 'notation.keyboard', 'notation.break'])
  assert(ribbonAction(id), id)
await tabAction('lyrics')
assert(ribbonAction('lyrics.above'))
assert(ribbonAction('lyrics.translate'))
await tabAction('nabc')
assert(ribbonAction('appearance.nabc'))
await tabAction('appearance')
assert(ribbonAction('appearance.spacing'))
await tabAction('study')
assert(!ribbonAction('play.rhythm'))
assert(!ribbonAction('play.chords'))
const listenMenu=find((a,n)=>a['aria-haspopup']==='menu'&&n.text==='Ouvir',byClass('menubar'))
listenMenu.attrs.onClick({detail:1})
await tick()
assert(!find(a=>a['data-action-id']==='play.rhythm'))
assert(!find((a,n)=>a.role==='menuitemcheckbox'&&n.children[1]?.text==='Tocar cifras'))
assert(!find((a,n)=>n.text?.includes('Interpretação rítmica'),byClass('menubar')))
listenMenu.attrs.onClick({detail:1})
await tick()
await tabAction('project')
assert(ribbonAction('project.new'))
for (const id of ['file.svg', 'file.png', 'file.print', 'file.latex'])
  assert(ribbonAction(id), id)
assert(!ribbonAction('file.pdfImage'))
await tabAction('home')
assert(ribbonAction('select.syllable'))
for (const id of ['file.open', 'lyrics.edit', 'syllable.open', 'notation.insert', 'notation.shape', 'file.save', 'file.print'])
  assert(ribbonAction(id), id)
// Os controles aparecem só quando há conteúdo fora da área visível.
const toolbar = byClass('toolbar-groups')
const writing = find(a => a.role === 'group' && a['aria-label'] === 'Escrita', toolbar)
assert(writing)
for (const id of ['lyrics.edit', 'notation.insert', 'notation.shape'])
  assert(find(a => a['data-action-id'] === id, writing), id)
const viewport = find(a => a.class === 'viewport', toolbar)
const track = find(a => a.class === 'track', toolbar)
const arrow = label => find(a => a['aria-label'] === label, toolbar)
assert(!arrow('Mais ferramentas'))
track.scrollWidth = viewport.scrollWidth = 1200
viewport.scrollLeft = 0
viewport.attrs.onScroll()
await tick()
assert(arrow('Ferramentas anteriores').attrs.disabled)
assert(!arrow('Mais ferramentas').attrs.disabled)
let distanceScrolled
viewport.scrollBy = ({ left }) => { distanceScrolled = left }
arrow('Mais ferramentas').attrs.onClick()
assert(distanceScrolled > 0)
viewport.scrollLeft = 1200 - viewport.clientWidth
viewport.attrs.onScroll()
await tick()
assert(arrow('Mais ferramentas').attrs.disabled)
assert(!arrow('Ferramentas anteriores').attrs.disabled)
track.scrollWidth = viewport.scrollWidth = 620
viewport.scrollLeft = 0
viewport.attrs.onScroll()
await tick()
assert(!arrow('Mais ferramentas'))
const initialCommands = commands.length
const initialEdits = edits.length
await menuItem('Exibir', 'Interface avançada')
assert(byClass('rail') && byClass('advanced'))
await menuItem('Exibir', 'Interface iniciante')
assert(!byClass('rail') && byClass('beginner'))
assert.equal(commands.length, initialCommands)
assert.equal(edits.length, initialEdits)
await tabAction('notation')
assert(ribbonAction('notation.shape').attrs.disabled)
await ribbonAction('notation.insert').attrs.onClick()
await tick()
assert.equal(commands.length, initialCommands)
assert.equal(edits.length, initialEdits)
assert(byClass('context-strip').attrs.class.includes('insert'))
await menuItem('Exibir', 'Interface avançada')
assert(byClass('context-strip').attrs.class.includes('insert'))
assert.equal(ribbonAction('notation.insert').attrs['aria-pressed'], true)
assert.equal(ribbonAction('notation.shape').attrs['aria-pressed'], false)
await menuItem('Exibir', 'Interface iniciante')
assert(byClass('context-strip').attrs.class.includes('insert'))
action('Voltar a selecionar')
await tick()
assert(!byClass('context-strip').attrs.class.includes('insert'))
await tabAction('home')
action('Recolher ferramentas')
await tick()
assert(!byClass('toolbar-groups'))
await tabAction('home')
assert(byClass('toolbar-groups'))
// O tour troca a categoria apenas para mostrar o comando certo e não grava
// a expansão. Exercita os 12 alvos, saída por botão, Esc e conclusão.
await tabAction('study')
action('Recolher ferramentas')
await tick()
const oldStorage = globalThis.localStorage
const tourWrites = []
globalThis.localStorage = {
  getItem: () => null,
  setItem: (key, value) => tourWrites.push([key, value]),
}
const matchTourSelector = (node, selector) => {
  if (selector.startsWith('.')) return node.attrs.class?.split(' ').includes(selector.slice(1))
  const match = selector.match(/^\[([^=]+)="([^"]+)"\]$/)
  return match && node.attrs[match[1]] === match[2]
}
const targets = []
document.querySelector = selector => {
  const parts = selector.split(' ')
  const target = find((_, n) => {
    if (!matchTourSelector(n, parts.at(-1))) return false
    let ancestor = n.parent
    for (const part of parts.slice(0, -1).reverse()) {
      while (ancestor && !matchTourSelector(ancestor, part)) ancestor = ancestor.parent
      if (!ancestor) return false
      ancestor = ancestor.parent
    }
    return true
  })
  targets.push(selector)
  assert(target, 'Alvo do tour ausente: ' + selector)
  return target
}
const tourButton = label => find((a, n) => n.type === 'button' && n.text?.trim() === label, byClass('tour'))
const assertTourClosed = () => {
  assert(!byClass('tour'))
  assert(!byClass('toolbar-groups'))
  assert.equal(find(a => a['data-toolbar-tab'] === 'study').attrs['aria-pressed'], true)
  assert(!tourWrites.some(([key]) => key === 'notker.preferences'))
}
for (const exit of ['button', 'escape', 'finish']) {
  await menuItem('Ajuda', 'Tour pela janela')
  assert(byClass('tour') && byClass('toolbar-groups'))
  for (let step = 1; step <= (exit === 'finish' ? 11 : 2); step++) {
    tourButton('Avançar').attrs.onClick()
    await tick()
    assert(byClass('spot'), 'Passo ' + (step + 1))
    if (step === 2) assert(ribbonAction('notation.insert'))
    if (step === 8) assert(ribbonAction('lyrics.aboveMode'))
  }
  if (exit === 'button') tourButton('Sair do tour').attrs.onClick()
  else if (exit === 'escape') byClass('tour').attrs.onKeydown({
    key: 'Escape', preventDefault() {}, stopPropagation() {},
  })
  else tourButton('Começar a usar').attrs.onClick()
  await tick()
  assertTourClosed()
}
assert.equal(new Set(targets).size, 11)
assert.equal(commands.length, initialCommands)
assert.equal(edits.length, initialEdits)
delete document.querySelector
if (oldStorage) globalThis.localStorage = oldStorage
else delete globalThis.localStorage
await tabAction('home')
action('Recolher painel')
await tick()
assert(byClass('rail'))
assert(!find((a) => a.title?.startsWith('Inserir Virga')))
action('Divisões')
await tick()
assert(!byClass('rail') && find((a) => a.title?.startsWith('Inserir Maior')))
action('Recolher painel')
await tick()
assert(byClass('rail'))
action('Neumas simples')
await tick()
// Na paleta de inserção, o mesmo gesto só deve mover a nota provisória.
find((a) => a.title?.startsWith('Inserir Virga')).attrs.onClick({ shiftKey: false })
await tick()
fire('Pointerdown', p)
fire('Pointermove', p, 1)
await tick()
assert(byClass('preview'))
assert.equal(capture, undefined)
fire('Pointerup', p, 1)
fire('Contextmenu', p)
await tick()
assert(!byClass('preview'))

fire('Pointermove', p)
await tick()
assert.equal(byClass('pointed').attrs['data-note'], 1)
fire('Pointerdown', p)
fire('Pointerup', p, 0.25)
await tick()
assert.equal(byClass('selected').attrs['data-note'], 1)
assert.equal(previews.length, 0)

fire('Pointerdown', p)
fire('Pointermove', p, 4)
await tick()
const apex = byClass('pointed')
assert(apex.children.some((n) => n.type === 'line' && n.attrs.y1 === 0))
fire('Pointercancel', p)
await tick()

for (const reason of [
  'Escape',
  'blur',
  'Lostpointercapture',
  'Pointercancel',
  'context',
  'outside',
  'origin',
]) {
  fire('Pointerdown', p)
  fire('Pointermove', p, -2)
  await tick()
  assert(byClass('projected'))
  assert(point(1).clientY > p.clientY)
  if (reason === 'Escape')
    window.dispatchEvent(Object.assign(new Event('keydown'), { key: 'Escape' }))
  else if (reason === 'blur') window.dispatchEvent(new Event('blur'))
  else if (reason === 'context') fire('Contextmenu', p)
  else if (reason === 'outside') fire('Pointermove', p, 9)
  else if (reason === 'origin') fire('Pointermove', p)
  else fire(reason, p)
  await tick()
  assert(!byClass('projected'))
  fire('Pointerup', p, reason === 'outside' ? 9 : reason === 'origin' ? 0 : 1)
  await tick()
  assert.equal(capture, undefined)
  assert.deepEqual(point(1), p)
}
// Cancelar também descarta a altura que aguardava a prévia em execução.
const cancelledPreviews = previews.length
fire('Pointerdown', p)
fire('Pointermove', p, 2)
await tick()
fire('Pointermove', p, -1)
await tick()
window.dispatchEvent(Object.assign(new Event('keydown'), { key: 'Escape' }))
await tick()
late(up.groups[1])
await tick()
assert.equal(previews.length, cancelledPreviews + 1)
assert(!byClass('projected'))
assert.equal(capture, undefined)
assert.deepEqual(edits, [])
// Arraste uma nota diferente da seleção atual. Atrase uma prévia e faça
// várias mudanças de altura: só a última entra na fila, sem mostrar a antiga.
const beforeClickTone = tones.length
fire('Pointerdown', point(0))
fire('Pointerup', point(0))
await tick()
assert.equal(byClass('selected').attrs['data-note'], 0)
assert.equal(tones.length, beforeClickTone + 1)
assert(Math.abs(tones.at(-1) - 261.63 * 2 ** (original.groups.flatMap(g=>g.symbols).find(s=>s.kind==='note').semitones / 12)) < 0.1)
const beforeDragTone = tones.length
fire('Pointerdown', p)
const previewCount = previews.length
fire('Pointermove', p, 2)
await tick()
for (const steps of [-1, -2, 1]) {
  fire('Pointermove', p, steps)
  await tick()
}
assert.equal(previews.length, previewCount + 1, 'não acumule projeções durante o arrasto')
assert(!byClass('projected'))
late(down.groups[1])
await tick()
await tick()
assert.equal(previews.length, previewCount + 2, 'apenas a última altura precisa ser projetada')
assert(byClass('projected'))
assert(point(1).clientY < p.clientY)
assert.deepEqual(edits, [])
assert.equal(tones.length, beforeDragTone)
assert.deepEqual(previews.at(-1), { piece: 0, group: 1, index: 1, delta: 1 })
fire('Pointerup', p, 1)
await tick()
assert.deepEqual(edits, [{ piece: 0, index: 1, edit: { type: 'step', value: 1 } }])
assert.equal(tones.length, beforeDragTone + 1)
assert(Math.abs(tones.at(-1) - 493.89) < 0.1)
action('Desfazer')
await tick()
assert.deepEqual(point(1), p)
action('Refazer')
await tick()
assert.equal(byClass('selected').attrs['data-note'], 1)
assert(point(1).clientY < p.clientY)

await openFile()
const notes = study.groups.flatMap((g) => g.symbols.filter((s) => s.kind === 'note'))
for (const zoom of [0.75, 1, 1.25]) {
  scale = (920 / 7400) * zoom
  for (const note of notes) {
    const center = point(note.index)
    fire('Pointermove', center, 0, { clientX: center.clientX + 0.45 * 52 * scale })
    await nextTick()
    assert.equal(byClass('pointed')?.attrs['data-note'], note.index)
    fire('Pointerdown', center)
    fire('Pointerup', center)
    await nextTick()
    assert.equal(byClass('selected').attrs['data-note'], note.index, 'zoom ' + zoom)
  }
}
assert.equal(edits.length, 1)
async function key(key, extra = {}) {
  window.dispatchEvent(Object.assign(new Event('keydown', { cancelable: true }), { key, ...extra }))
  await tick()
}
const byText = (text) => find((a, n) => n.type === 'button' && !a['data-toolbar-tab'] && !a['data-action-id'] && n.text?.trim().startsWith(text))
const ranged = (index) => find((a) => a['data-note'] === index).attrs.class.includes('ranged')
// A clave inicial está escrita no GABC. As demais são repetições da diagramação.
const systems = sheet.children.filter((n) => n.attrs['data-box']?.startsWith('Sistema '))
assert(systems.length > 1)
assert.deepEqual(
  systems.map((row) => !!find((a) => a.class === 'clef-hit', row)),
  systems.map((_, i) => i === 0),
)
byClass('clef-hit').attrs.onContextmenu({
  preventDefault() {},
  stopPropagation() {},
  ...point(0),
})
await tick()
byText('Remover sinal da pauta').attrs.onClick()
await tick()
assert.deepEqual(commands.pop().operation, { type: 'removeSign', group: 0, ordinal: 0 })
await key('ArrowLeft', { shiftKey: true })
assert(ranged(70) && ranged(71) && !ranged(69))
await key('c', { ctrlKey: true })
assert.equal(commands.at(-1).action.type, 'copy')
await key('ArrowUp')
assert.deepEqual(commands.at(-1), {
  piece: 0,
  first: 70,
  last: 71,
  action: { type: 'transpose', delta: 1 },
})
await key('Delete')
assert(find((a) => a.role === 'alertdialog'))
await key('Escape')
assert(!find((a) => a.role === 'alertdialog'))
assert.equal(commands.length, 2)

// Arrastar desenha um retângulo. O que ele toca fica selecionado, e as notas formam um trecho.
const start = point(0)
const last = point(11)
const corner = { clientX: start.clientX - 22, clientY: start.clientY - 26 }
const end = { clientX: last.clientX, clientY: last.clientY + 12 }
fire('Pointerdown', corner)
assert(!byClass('marquee'))
fire('Pointermove', end)
await nextTick()
assert(byClass('marquee'))
assert(ranged(0) && ranged(11) && !ranged(12))
fire('Pointerup', end)
await tick()
assert(!byClass('marquee'))
assert(ranged(0) && ranged(11) && !ranged(12))
await key('Escape')
assert(!ranged(10))
fire('Pointerdown', point(16), 0, { shiftKey: true })
fire('Pointerup', point(16))
await tick()
assert(ranged(11) && ranged(16) && !ranged(17))
await key('Escape')

const countBefore = commands.length
for (const [name, sign] of [
  ['Mínima', ','],
  ['Clave de fá', 'f3'],
  ['Dó com ♭', 'cb3'],
  ['Vírgula', '\x60'],
  ['Dom. 1', ';1'],
  ['Dom. 2', ';2'],
  ['Dom. 3', ';3'],
  ['Dom. 6', ';6'],
  ['Bemol', 'hx'],
  ['Bequadro', 'hy'],
  ['Sustenido', 'h#'],
  ['Custos', 'h+'],
  ['Quebra esticada', 'z'],
  ['Quebra sem esticar', 'Z'],
]) {
  find((a) => a.title?.startsWith('Inserir ' + name)).attrs.onClick({ shiftKey: false })
  await tick()
  const loc = point(0)
  const extra = { clientX: loc.clientX + (name.startsWith('Quebra') ? 12 : -10), stopPropagation() {} }
  fire('Pointermove', loc, 1, extra)
  await nextTick()
  assert(byClass('preview'))
  fire('ClickCapture', loc, 1, extra)
  await tick()
  assert.equal(commands.at(-1).operation.sign, sign)
  if (/z/i.test(sign)) assert(commands.at(-1).operation.after)
  await key('Escape')
}
assert.equal(commands.length, countBefore + 14)
function context(index) {
  find((a) => a['data-note'] === index).parent.attrs.onContextmenu({
    preventDefault() {},
    stopPropagation() {},
    ...point(index),
  })
}
// O menu é curto. Os ajustes raros ficam em uma janela, e os sinais, na paleta.
async function adjust(index) {
  context(index)
  await tick()
  byText('Ajustes avançados').attrs.onClick()
  await tick()
  assert(!byClass('popup') && noteDialog())
}
const noteDialog = () => find((a) => a['aria-labelledby'] === 'note-title')
const inDialog = (text) => find((a, n) => n.type === 'button' && !a['data-toolbar-tab'] && !a['data-action-id'] && n.text?.trim().startsWith(text), noteDialog())
async function finish() {
  inDialog('Concluir').attrs.onClick()
  await tick()
  assert(!noteDialog())
}
/** Um sinal da paleta, na nota escolhida pelo botão direito. */
async function putSign(index, label) {
  context(index)
  await tick()
  find((a) => a.class === 'back').attrs.onPointerdown({ target: 1, currentTarget: 1 })
  await tick()
  if (byClass('rail')) action('Neumas simples')
  else byText('Paletas')?.attrs.onClick()
  await tick()
  if (!signButton(label)) {
    find((a, n) => a.class === 'heading' && descend(n, (c) => c.type === 'Marcas da nota').length).attrs.onClick()
    await tick()
  }
  signButton(label).attrs.onClick()
  await tick()
}
const signButton = (label) => find((a, n) => n.type === 'button' && a.title?.startsWith(label + ' ·'))
context(1)
await tick()
assert(byClass('popup'))
assert.equal(byClass('selected').attrs['data-note'], 1)
assert(descend(byClass('popup'), (n) => n.type === 'button').length <= 12)
find((a) => a.class === 'back').attrs.onPointerdown({ target: 1, currentTarget: 1 })
await tick()
assert(!byClass('popup'))
await putSign(1, 'Auctus ↑')
assert.deepEqual(commands.at(-1).operation, { type: 'mark', sign: '<', index: 1 })
// A liquescência vale para a última nota do neuma, mesmo com a primeira escolhida.
await putSign(0, 'Deminutus')
assert.deepEqual(commands.at(-1).operation, { type: 'mark', sign: '~', index: 1 })
await putSign(1, 'Initio debilis')
assert.deepEqual(commands.at(-1).operation, { type: 'mark', sign: '-', index: 0 })
context(1)
await tick()
byText('Comentário…').attrs.onClick()
await tick()
assert(!byClass('popup'))
const commentForm = () => find((a) => a['aria-labelledby'] === 'comment-title')
const commentField = find((a, n) => n.type === 'textarea', commentForm())
commentField.attrs['onUpdate:modelValue']('conferir\n\n com o códice ')
await tick()
commentForm().attrs.onSubmit({ preventDefault() {} })
await tick()
assert.deepEqual(commands.at(-1).operation, {
  type: 'comment',
  group: 1,
  comments: ['conferir', 'com o códice'],
})
assert(!commentForm())
await key('F2')
assert(byClass('inline-lyric'))
const syllable = find((a) => a['aria-label'] === 'Sílaba na pauta')
const originalLyric = syllable.value
syllable.setSelectionRange(0, originalLyric.length)
find((a) => a['aria-label'] === 'Negrito').attrs.onClick()
await tick()
assert.equal(syllable.value, '<b>' + originalLyric + '</b>')
syllable.setSelectionRange(syllable.value.length, syllable.value.length)
find((a) => a.title === 'Inserir ℣').attrs.onClick()
await tick()
assert.equal(syllable.value, '<b>' + originalLyric + '</b><sp>V/</sp>.')
byClass('inline-lyric').attrs.onSubmit({ preventDefault() {} })
await tick()
assert(commands.at(-1).changes)
assert(!byClass('inline-lyric'))
// Soltar um item da paleta fora da página não deve inserir nada.
const button = find((a) => a.title?.startsWith('Inserir Maior'))
const dataTransfer = { setData() {} }
const operations = commands.length
button.attrs.onDragstart({ dataTransfer })
await tick()
button.attrs.onDragend()
await tick()
assert.equal(commands.length, operations)
button.attrs.onDragstart({ dataTransfer })
await tick()
fire('Dragover', point(0))
await tick()
assert(byClass('preview'))
fire('Drop', point(0))
button.attrs.onDragend()
await tick()
assert.equal(commands.at(-1).operation.sign, ':')
assert.equal(commands.length, operations + 1)
assert(!byClass('preview'))

// Item 05 do roteiro manual. No centro do pes, a virga entra entre as notas.
opened = lab
await openFile()
fire('Pointerdown', point(0))
fire('Pointerup', point(0))
await tick()
const beforeRibbonInsert = commands.length
const beforeRibbonEdits = edits.length
await tabAction('home')
assert(ribbonAction('notation.shape').attrs['aria-pressed'])
const insertFromPalette = find(a => a['data-action-id'] === 'notation.insert', byClass('shape-guide'))
assert(insertFromPalette)
await insertFromPalette.attrs.onClick()
await tick()
assert(ribbonAction('notation.insert').attrs['aria-pressed'])
assert(!ribbonAction('notation.shape').attrs['aria-pressed'])
await tabAction('notation')
assert(ribbonAction('notation.insert').attrs['aria-pressed'])
find((a) => a.title?.startsWith('Inserir Virga')).attrs.onClick({ shiftKey: false })
assert.equal(commands.length, beforeRibbonInsert)
assert.equal(edits.length, beforeRibbonEdits)
await tick()
const ky = point(0)
const beforeInsert = tones.length
fire('Pointermove', ky)
await tick()
assert(byClass('preview'))
assert.equal(tones.length, beforeInsert)
fire('ClickCapture', ky, 0, { stopPropagation() {} })
await tick()
assert.deepEqual(commands.at(-1).slot, {
  group: 1,
  anchor: 0,
  after: true,
  position: 'g',
  shape: 'virga',
})
assert.equal(byClass('selected').attrs['data-note'], 1)
assert.equal(tones.length, beforeInsert + 1)
assert(Math.abs(tones.at(-1) - 392) < 0.1)
fire('Pointermove', point(2))
await tick()
assert(byClass('preview'))
await key('Escape')
assert(!byClass('preview'))
// Código e Dividido compartilham o rascunho, inclusive no erro e na digitação rápida.
source = readFileSync(insertedPath, 'utf8')
const field = () => find((a) => a['aria-label'] === 'Código GABC')
const input = (value) => field().attrs.onInput({ target: { value } })
action('Dividido')
await tick()
assert.equal(field().attrs.value, source)
assert(byClass('music') && byClass('key'))
const selection = () => field().attrs.value.slice(field().selectionStart, field().selectionEnd)
const cursor = async (start, end = start) => {
  document.activeElement = field()
  field().setSelectionRange(start, end)
  field().attrs.onClick()
  await tick()
}
// A virga inteira, inclusive o sufixo, corresponde a uma única nota.
assert.equal(selection(), 'gv')
assert(byClass('linked'))
const kyStart = source.indexOf('ggvh')
await cursor(kyStart + 2)
assert.equal(byClass('selected').attrs['data-note'], 1)
await cursor(kyStart + 3)
assert.equal(byClass('selected').attrs['data-note'], 2)
await cursor(kyStart - 3, kyStart - 1)
assert(ranged(0) && ranged(1) && ranged(2) && !ranged(3))
await cursor(kyStart + 1, source.indexOf('ri(i)') + 4)
assert(!ranged(0) && ranged(1) && ranged(3) && !ranged(4))
await viewCode()
await tick()
action('Dividido')
await tick()
assert(ranged(1) && ranged(3))
byClass('workspace').attrs.onPointerdownCapture()
assert(document.activeElement === null)
await key('ArrowRight')
assert.equal(selection(), 'g.')
await key('ArrowLeft', { shiftKey: true })
assert.equal(selection(), 'i)e(g.')
await key('Escape')
const broken = '%%\nKý🎵('
input(broken)
await tick()
action('Aplicar (Ctrl+Enter)')
await tick()
assert(byClass('invalid'))
await key('p', { ctrlKey: true })
assert(!byClass('print-preview'))
assert.equal(field().attrs.value, broken)
action('Ir para a linha')
assert.equal(selection(), '(')
assert(byClass('problem'))
assert(byClass('workspace').attrs.inert)
assert(find((a) => a['data-note'] === 39))
assert(find((a) => a.title === 'Partitura').attrs.disabled)
await viewCode()
await tick()
assert.equal(field().attrs.value, broken)
action('Restaurar a última')
await tick()
assert.equal(field().attrs.value, source)
assert(!byClass('invalid'))
const labText = readFileSync(labPath, 'utf8')
input(labText + '% slow')
await tick()
const enter = Object.assign(new Event('keydown', { cancelable: true }), {
  key: 'Enter',
  ctrlKey: true,
})
Object.defineProperty(enter, 'target', { value: new HTMLTextAreaElement() })
window.dispatchEvent(enter)
await tick()
assert(enter.defaultPrevented)
document.activeElement = field()
input(labText)
const typed = labText.indexOf('ri(i)') + 4
field().setSelectionRange(typed, typed)
delayCode()
await tick()
assert.equal(field().attrs.value, labText)
await new Promise((done) => setTimeout(done, 500))
await tick()
assert.deepEqual(codeEdits.at(-1), { piece: 0, text: labText })
action('Dividido')
await tick()
assert.equal(byClass('selected').attrs['data-note'], 2)
assert.equal(field().selectionStart, typed)
assert.equal(field().selectionEnd, typed)
document.activeElement = null
assert(!find((a) => a['data-note'] === 39))
assert(find((a) => a['data-note'] === 38))
await key('ArrowUp')
await tick()
assert.equal(field().attrs.value, readFileSync(files[1], 'utf8'))
action('Desfazer')
await tick()
assert.equal(field().attrs.value, readFileSync(files[0], 'utf8'))
// A busca navega até a nota e uma substituição em lote é um só rascunho.
await key('f', { ctrlKey: true })
const search = find((a) => a['aria-label'] === 'Localizar texto')
search.attrs.onInput({ target: { value: 'g' } })
await tick()
assert(byClass('match'))
assert.equal(selection(), 'g')
assert(descend(root, n => String(n.attrs.class).includes('source-match')).length > 1)
await key('F3')
assert.equal(selection(), 'g')
assert.equal(byClass('selected').attrs['data-note'], 2)
await key('h', { ctrlKey: true })
find((a) => a['aria-label'] === 'Substituir por').attrs.onInput({ target: { value: '$&' } })
action('Substituir todas')
await tick()
assert.equal(field().attrs.value, source.split('g').join('$&'))
await key('Escape')
assert(!find((a) => a['aria-label'] === 'Localizar texto'))
assert(!byClass('source-match'))
action('Restaurar a última')
await tick()
assert.equal(field().attrs.value, source)
opened = nabc
source = readFileSync(sources.at(-1), 'utf8')
await openFile()
await cursor(source.indexOf('j|ta'))
assert.equal(byClass('selected').attrs['data-note'], 3)
await cursor(source.indexOf('gh|pe'))
assert.equal(byClass('selected').attrs['data-note'], 0)
await cursor(source.indexOf('vi|j'))
assert.equal(byClass('selected').attrs['data-note'], 0)
await cursor(source.indexOf('ri('), source.indexOf('ri(') + 2)
assert(ranged(2) && ranged(3) && !ranged(4))
// A WebView não deve navegar para um arquivo largado. A paleta usa um tipo próprio.
for (const type of ['dragover', 'drop']) {
  const dragEvent = types => Object.assign(new Event(type, { cancelable: true }), { dataTransfer: { types } })
  assert.equal(window.dispatchEvent(dragEvent(['Files'])), false)
  assert.equal(window.dispatchEvent(dragEvent(['application/x-notker'])), true)
}
// A impressão e os anexos não substituem a peça ou a seleção do editor.
const beforePrint = field().attrs.value
await key('p', { ctrlKey: true })
assert(byClass('print-preview'))
assert(find(a => a.class?.split(' ').includes('engraving'), byClass('print-preview')))
assert(byClass('paper'))
assert(byClass('pager'))
assert(!find(a => a['aria-label'] === 'Disposição do PDF', byClass('print-preview')))
const printButtons = descend(byClass('print-toolbar'), n => n.type === 'button')
const hasLabel = (button, label) => button.text === label ||
  button.children.some(child => child.type.trim() === label || child.text === label)
assert.equal(printButtons.filter(button => hasLabel(button, 'Exportar PDF…')).length, 1)
assert(printButtons.some(button => hasLabel(button, 'Imprimir…')))
const entries = () => byClass('print-options').children.filter((n) => n.attrs.class === 'entry')
assert.equal(entries().length, 1)
await byClass('wide').attrs.onClick()
await tick()
assert.equal(entries().length, 3)
action('Remover da impressão')
await tick()
assert.equal(entries().length, 2)
action('Voltar ao editor')
await tick()
assert(!byClass('print-preview'))
assert.equal(field().attrs.value, beforePrint)
assert(ranged(2) && ranged(3) && !ranged(4))
// As opções da aba Aparência reposicionam o mesmo campo sem editar o arquivo.
const choose = async (label, value) => {
  const select = find((a) => a['aria-label'] === label)
  select.options = [{ value, selected: true }]
  select.change()
  await tick()
}
const layerY = () => Number(byClass('nabc').attrs.transform.split(' ')[1].slice(0, -1))
await tabAction('nabc')
assert(!ribbonAction('appearance.nabc').attrs.disabled)
await ribbonAction('appearance.nabc').attrs.onClick()
await tick()
assert(layerY() < 0)
await choose('Exibição de NABC', 'below')
assert(layerY() > 0)
await choose('Tradição da linha única', 'grelaon')
assert(!byClass('nabc'))
await choose('Exibição de NABC', 'triplex')
assert(layerY() > 0)
await choose('Notação acima da pauta no Triplex', 'gregall')
assert(layerY() < 0)
await choose('Notação abaixo da pauta no Triplex', 'gregall')
assert(layerY() > 0)
await choose('Exibição de NABC', 'hidden')
assert(!byClass('nabc'))
await choose('Exibição de NABC', 'auto')
assert(layerY() < 0)
assert.equal(field().attrs.value, beforePrint)
await tabAction('home')
const ancient = find((a) => a['data-segment'] === 1 && a['data-layer'] === 0)
assert(ancient)
ancient.attrs.onDblclick({ type: 'dblclick', preventDefault() {}, stopPropagation() {}, clientX: 180, clientY: 270 })
await tick()
assert.equal(find((a) => a['aria-label'] === 'Transcrição NABC').value, 'ta')
byText('Laon').attrs.onClick()
await tick()
find((a) => a['aria-label'] === 'Adicionar un').attrs.onClick({ shiftKey: false })
await tick()
byText('Aplicar NABC').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, {
  type: 'nabc',
  group: 2,
  updates: [{ segment: 1, layer: 1, value: 'un' }],
})
// O catálogo e as letras alteram o rascunho. A pauta só muda ao aplicar.
const openAlignment = async () => {
  opened = aligned
  source = readFileSync(sources.at(-2), 'utf8')
  await openFile()
  context(0)
  await tick()
  find((a) => a.class === 'back').attrs.onPointerdown({ target: 1, currentTarget: 1 })
  await tick()
  if (byClass('rail')) action('Neumas NABC')
  else action('Inserir e editar neumas')
  await tick()
  find((a, n) => n.type === 'button' && n.text === 'Editar', byClass('nabc-mode')).attrs.onClick()
  await tick()
}
await openAlignment()
byText('Catálogo').attrs.onClick()
await tick()
await choose('Família NABC', 'cl')
find((a) => a['aria-label'] === 'Adicionar cl!pi').attrs.onClick({ shiftKey: true })
await tick()
byText('Letras').attrs.onClick()
await tick()
assert(find((a) => a['aria-label'] === 'lsc ao centro').attrs.disabled)
find((a) => a['aria-label'] === 'lsc acima à esquerda').attrs.onClick()
await tick()
assert.equal(find((a) => a['aria-label'] === 'Transcrição NABC').value, 'cl!pilsc1')
assert(byText('Ajustar alinhamento').attrs.disabled)
byText('Aplicar NABC').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, {
  type: 'nabc',
  group: 1,
  updates: [{ segment: 0, layer: 0, value: 'cl!pilsc1' }],
})
// A captura no grupo SVG seleciona o descritor clicado, inclusive em outro nível de zoom.
async function openTriplex() {
  opened = structuredClone(aligned)
  opened.groups[1].segments[0].fields[0] = 'vi/ta'
  source = readFileSync(sources.at(-2), 'utf8')
  await openFile()
  return find((a) => a['data-segment'] === 0 && a['data-layer'] === 0)
}
const hitAncient = (g, i) => ({
  pointerId: 7,
  isPrimary: true,
  button: 0,
  clientX: 120,
  clientY: 90,
  currentTarget: g,
  target: { closest: () => null, getAttribute: (key) => (key === 'data-unit' ? String(i) : null) },
  preventDefault() {},
  stopPropagation() {},
})
const firstField = await openTriplex()
const tap = hitAncient(firstField, 0)
const beforeDrag = commands.length
firstField.attrs.onPointerdown(tap)
assert.equal(capture, 7)
fire('Pointermove', tap, 1)
await tick()
assert(byClass('moving'))
window.dispatchEvent(Object.assign(new Event('keydown'), { key: 'Escape' }))
fire('Pointerup', tap, 1)
await tick()
assert.equal(commands.length, beforeDrag)
assert.equal(capture, undefined)
assert(!byClass('moving'))
firstField.attrs.onPointerdown(tap)
const step = firstField.attrs['font-size'] * scale
const offset = {
  ...tap,
  clientX: tap.clientX + step * 0.26,
  clientY: tap.clientY - (step * 0.574) / 2,
}
fire('Pointermove', offset)
fire('Pointerup', offset)
firstField.attrs.onClick(tap)
await tick()
assert(!byClass('popup'))
assert.deepEqual(commands.at(-1).operation, {
  type: 'nabc',
  group: 1,
  updates: [{ segment: 0, layer: 0, value: '/vihhta' }],
})
const field09 = await openTriplex()
const hit09 = hitAncient(field09, 0)
field09.attrs.onPointerdown(hit09)
fire('Pointerup', hit09)
field09.attrs.onClick(hit09)
await tick()
assert(byClass('chosen') && !byClass('popup'))
field09.attrs.onDblclick({ ...hit09, type: 'dblclick' })
await tick()
const transcription = () => find((a) => a['aria-label'] === 'Transcrição NABC').value
const press = async (label) => {
  find((a) => a['aria-label'] === label).attrs.onClick()
  await tick()
}
await press('Subir neuma NABC')
assert.equal(transcription(), 'vihg/ta')
byText('Pontos').attrs.onClick()
await tick()
await press('Usar pp2')
assert.equal(transcription(), 'vihgpp2/ta')
await press('Editar pp2')
byText('Remover sinal').attrs.onClick()
await tick()
assert.equal(transcription(), 'vihg/ta')
byText('Letras').attrs.onClick()
await tick()
await press('lsc acima à esquerda')
await press('Editar lsc1')
await press('lsc abaixo à direita')
assert.equal(transcription(), 'vihglsc9/ta')
await choose('Neuma do campo NABC', '1')
await press('Descer neuma NABC')
assert.equal(transcription(), 'vihglsc9/tahe')
byText('Aplicar NABC').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, {
  type: 'nabc',
  group: 1,
  updates: [{ segment: 0, layer: 0, value: 'vihglsc9/tahe' }],
})
for (const count of [1, null]) {
  await openAlignment()
  byText('Ajustar alinhamento').attrs.onClick()
  await tick()
  if (count) await choose('Nova divisão das notas', String(count))
  byText(count ? 'Mover divisão' : 'Unir segmentos').attrs.onClick()
  await tick()
  assert.deepEqual(commands.at(-1).operation, { type: 'alignNabc', group: 1, left: 0, count })
}
opened = structuredClone(aligned)
opened.groups[1].segments[1].fields[1] = 'zz'
source = readFileSync(sources.at(-2), 'utf8')
await openFile()
byClass('nabc-issue').attrs.onClick()
await tick()
assert.equal(find((a) => a['aria-label'] === 'Transcrição NABC').value, 'zz')
assert(ranged(2) && ranged(3) && !ranged(0))
byText('Limpar').attrs.onClick()
await tick()
byText('Aplicar NABC').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, {
  type: 'nabc',
  group: 1,
  updates: [{ segment: 1, layer: 1, value: '' }],
})
for (const [label, sign] of [
  ['Mora dupla', '..'],
  ['Cavum', 'r'],
  ['Linea cava', 'r0'],
  ['Acento inv.', 'r2'],
  ['Semic. inv.', 'r5'],
]) {
  await putSign(0, label)
  assert.deepEqual(commands.at(-1).operation, { type: 'mark', index: 0, sign })
}
await adjust(0)
await choose('Altura da voz sobreposta', 'f')
inDialog('Sobrepor dois').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, { type: 'overlay', index: 0, pitch: 'f' })
await finish()
await adjust(0)
await choose('Tipo de arco', 'ocb')
inDialog('Inserir arco').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, { type: 'bracket', index: 0, kind: 'ocb', mm: 33 })
// Fusão, espaço e custos: cada um em um lugar só.
const lastOp = () => commands.at(-1).operation
await finish()
await adjust(0)
inDialog('Fundir com a próxima').attrs.onClick()
await tick()
assert.deepEqual(lastOp(), { type: 'boundary', index: 0, sign: '@' })
await finish()
await adjust(0)
find((a) => a['aria-label'] === 'Tipo de espaço').attrs.onChange({ target: { value: '/0' } })
await tick()
assert.deepEqual(lastOp(), { type: 'noteExtra', index: 0, kind: 'space', value: '/0' })
await finish()
await adjust(0)
const spaced = commands.length
find((a) => a['aria-label'] === 'Tipo de espaço').attrs.onChange({ target: { value: 'factor' } })
await tick()
assert.equal(commands.length, spaced)
find((a, n) => n.type === 'button' && n.text === 'Aplicar', find((a) => a['aria-label'] === 'Fator do espaço').parent.parent).attrs.onClick()
await tick()
assert.deepEqual(lastOp(), { type: 'noteExtra', index: 0, kind: 'space', value: '/[1]' })
await finish()
await adjust(0)
await choose('Quebra e custos', 'Z-')
find((a, n) => n.type === 'button' && n.text === 'Inserir', find((a) => a['aria-label'] === 'Quebra e custos').parent).attrs.onClick()
await tick()
assert.deepEqual(lastOp(), { type: 'sign', group: lastOp().group, anchor: 0, after: true, sign: 'Z-' })
await finish()
// A categoria Notação abre diretamente os modelos, mesmo após outro ajuste.
fire('Pointerdown', point(0))
fire('Pointerup', point(0))
await tick()
await tabAction('notation')
const beforeFigure = commands.length
assert(!ribbonAction('notation.figures').attrs.disabled)
await ribbonAction('notation.figures').attrs.onClick()
await tick()
assert(noteDialog())
assert.equal(find((a) => a['aria-label'] === 'Modelo de neuma', noteDialog()).parent.attrs.open, true)
assert.equal(commands.length, beforeFigure)
await choose('Modelo de neuma', 'gwig>.')
inDialog('Aplicar modelo').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, { type: 'pattern', index: 0, template: 'gwig>.' })
await finish()
context(0)
await tick()
byText('Dividir sílaba').attrs.onClick()
await tick()
const splitForm = () => find((a) => a['aria-labelledby'] === 'split-title')
find((a) => a['aria-label'] === 'Segunda sílaba').attrs['onUpdate:modelValue']('ri')
await tick()
splitForm().attrs.onSubmit({ preventDefault() {} })
await tick()
assert.equal(lastOp().type, 'split')
assert.equal(lastOp().right, 'ri')
assert(!splitForm())
// A entrada por teclado escreve no código, com só a pauta à vista e o cursor depois da nota.
opened = lab
source = readFileSync(labPath, 'utf8')
await openFile()
action('Partitura')
await tick()
assert(!field())
action('Escrever em GABC pelo teclado')
await tick()
await tick()
assert(byClass('compact') && byClass('sheet'))
const caret = source.indexOf('gh)') + 1
assert.deepEqual([field().selectionStart, field().selectionEnd], [caret, caret])
// Clicar em outra nota leva o cursor até ela. A tecla seguinte cai no código.
document.activeElement = null
await key('ArrowRight')
assert.equal(field().selectionStart, caret + 1)
const slots = commands.length
await key('h')
assert.equal(commands.length, slots)
// Os parênteses se fecham sozinhos, e o que se digita vira partitura.
const entry = field()
entry.setRangeText = function (text, from, to) {
  this.value = this.value.slice(0, from) + text + this.value.slice(to)
}
const type = async (key) => {
  entry.value = entry.attrs.value
  entry.attrs.onKeydown({ key, preventDefault() {}, stopPropagation() {} })
  await tick()
}
document.activeElement = entry
await type(')')
assert.equal(entry.selectionStart, caret + 2)
await type('(')
assert.equal(entry.attrs.value, source.slice(0, caret + 2) + '()' + source.slice(caret + 2))
assert.equal(entry.selectionStart, caret + 3)
await type('Backspace')
assert.equal(entry.attrs.value, source)
input(labText + '% rápido')
await tick()
// Sair aplica o que faltava. Um erro mantém a faixa aberta até ser corrigido.
positions.set(labText + '% rápido', positions.get(labText))
await key('Escape')
await tick()
assert.equal(codeEdits.at(-1).text, labText + '% rápido')
assert(!byClass('compact'))
action('Escrever em GABC pelo teclado')
await tick()
input(broken)
await tick()
await key('Escape')
await tick()
assert(byClass('compact') && find((a) => a.title?.startsWith('Restaurar a última')))
action('Restaurar a última')
await tick()
await key('Escape')
assert(!byClass('compact'))
document.activeElement = null
source = labText
// Em uma sílaba com NABC, ")" sai do grupo inteiro.
opened = nabc
source = readFileSync(sources.at(-1), 'utf8')
await openFile()
action('Escrever em GABC pelo teclado')
await tick()
await tick()
const ancientEntry = field()
ancientEntry.value = source
const close = source.indexOf(')', source.indexOf('gh|'))
ancientEntry.setSelectionRange(source.indexOf('gh|') + 2, source.indexOf('gh|') + 2)
ancientEntry.attrs.onKeydown({ key: ')', preventDefault() {}, stopPropagation() {} })
assert.equal(ancientEntry.selectionStart, close + 1)
await key('Escape')
opened = lab
source = labText
await openFile()
action('Dividido')
await tick()
await openTitle()
const titleForm = () => find((a) => a['aria-label'] === 'Metadados GABC')
assert(titleForm())
byText('Cancelar').attrs.onClick()
await tick()
assert(!find((a) => a['aria-label'] === 'Metadados GABC'))
await menuItem('Editar', 'Anotações da sílaba')
await tick()
assert(find((a) => a['aria-label'] === 'Anotações GABC'))
byText('Cancelar').attrs.onClick()
await tick()
const clickKey = async (key, extra = {}) => {
  const target = { closest: (s) => (s === '[data-erase]' ? { getAttribute: () => key } : null) }
  const at = { clientX: 5, clientY: 5 }
  fire('Pointerdown', at, 0, { target, ...extra })
  fire('Pointerup', at, 0, { target, ...extra })
  await tick()
}
// Texto acima: a ferramenta mostra o lugar, um clique abre o campo ali e uma sugestão já grava.
opened = study
await openFile()
const labelled = (label) => find((a) => a['aria-label'] === label)
await tabAction('lyrics')
assert(ribbonAction('lyrics.comment'))
ribbonAction('lyrics.aboveMode').attrs.onClick()
await tick()
assert(ribbonAction('lyrics.aboveMode').attrs['aria-pressed'])
fire('Pointermove', point(2))
await tick()
assert(byClass('above-ghost'))
fire('ClickCapture', point(2), 0, { stopPropagation() {} })
await tick()
assert(byClass('above-box'))
byText('Schola').attrs.onClick()
await tick()
const wrote = commands.at(-1)
const placedAbove = wrote.changes?.[0].lyric ?? wrote.operation.value
assert(/<alt>Schola<\/alt>|\[alt:Schola\]/.test(placedAbove), placedAbove)
assert(!byClass('above-box') && ribbonAction('lyrics.aboveMode').attrs['aria-pressed'])
await key('Escape')
assert(!ribbonAction('lyrics.aboveMode').attrs['aria-pressed'])
await tabAction('home')
// Tradução: a folha mostra o encaixe enquanto se escreve, e nada é gravado antes de aplicar.
await menuItem('Inserir', 'Tradução da peça')
assert(byClass('text-panel') && !byClass('rail'))
const beforeTranslation = commands.length
labelled('Tradução em sílabas').attrs['onUpdate:modelValue']('Es-tre-la')
await tick()
const shownTranslation = () =>
  descend(root, (n) => n.type === 'text' && n.attrs.class === 'translation').map((n) => descend(n, (c) => c.type === 'tspan')[0].text)
assert.deepEqual(shownTranslation().slice(0, 2), ['Es-', 'tre-'])
assert.equal(commands.length, beforeTranslation)
labelled('Tradução em sílabas').attrs.onBlur()
await tick()
assert.equal(commands.length, beforeTranslation + 1)
assert(commands.at(-1).changes[0].lyric.endsWith('[Es-]'))
action('Dividido')
await tick()
assert(!byClass('text-panel'))
// Cor de um texto só, pela faixa da seleção.
await clickKey('lyric:2')
labelled('Tamanho deste texto, em pontos').attrs.onChange({ target: { valueAsNumber: 14, value: '14' } })
await tick()
assert.match(commands.at(-1).operations[0].lyric, /^<v>\\fontsize\{14\}\{16\.8\}\\selectfont <\/v>/)
labelled('Cor deste texto').attrs.onClick({ preventDefault() {} })
await tick()
find((a, n) => n.type === 'button' && a.class === 'official', body).attrs.onClick()
await tick()
assert.match(commands.at(-1).operations[0].lyric, /^<v>\\color\{rgb,255:red,236;green,0;blue,140\}/)
// O seletor do sistema tira o foco da janela e avisa a cada cor provada. Só a última é gravada.
labelled('Cor deste texto').attrs.onClick({ preventDefault() {} })
await tick()
const systemColor = () => find((a) => a['aria-label'] === 'Escolher outra cor', body)
const hadFocus = document.hasFocus
document.hasFocus = () => false
const beforeColor = commands.length
systemColor().attrs.onClick({})
window.dispatchEvent(new Event('blur'))
for (const value of ['#112233', '#1a6b5f']) {
  systemColor().attrs.onInput({ target: { value } })
  systemColor().attrs.onChange({ target: { value } })
  await tick()
}
assert(systemColor())
assert.equal(commands.length, beforeColor)
window.dispatchEvent(new Event('focus'))
document.hasFocus = hadFocus
await tick()
assert.equal(commands.length, beforeColor + 1)
assert.match(commands.at(-1).operations[0].lyric, /red,26;green,107;blue,95/)
await key('Escape')
opened = nabc
source = readFileSync(sources.at(-1), 'utf8')
await openFile()
// Busca por regex usa a seleção real da área de código.
await key('f', { ctrlKey: true })
const regexSearch = find((a) => a['aria-label'] === 'Localizar texto')
action('Expressão regular')
regexSearch.attrs.onInput({ target: { value: 'g|h' } })
await tick()
assert(/^[gh]$/.test(selection()))
await key('Escape')
// Um sinal vale para o trecho inteiro, na paleta e no botão direito, e o trecho continua marcado.
opened = study
await openFile()
await key('ArrowRight', { shiftKey: true })
await key('ArrowRight', { shiftKey: true })
const wholeRange = (action) =>
  assert.deepEqual(commands.at(-1), { piece: 0, first: 0, last: 2, action: { delta: 0, ...action } })
find((a, n) => n.type === 'button' && a.title?.startsWith('Episema H')).attrs.onClick({})
await tick()
wholeRange({ type: 'edit', edit: { type: 'horizontal' } })
assert(ranged(0) && ranged(2) && !ranged(3))
const shapeButton = (label) => find((a) => new RegExp('^(Inserir|Mudar .* para) ' + label).test(a.title ?? ''))
await tabAction('notation')
assert(!ribbonAction('notation.shape').attrs.disabled)
await ribbonAction('notation.shape').attrs.onClick()
await tick()
assert(ranged(0) && ranged(2) && !ranged(3))
shapeButton('Virga').attrs.onClick({ shiftKey: false })
await tick()
wholeRange({ type: 'edit', edit: { type: 'shape', value: { shape: 'virga' } } })
signButton('Acento inv.').attrs.onClick()
await tick()
wholeRange({ type: 'mark', sign: 'r2' })
context(1)
await tick()
byText('Mora').attrs.onClick()
await tick()
wholeRange({ type: 'edit', edit: { type: 'mora' } })
// Fora do trecho, o botão direito vale só para a nota clicada.
context(5)
await tick()
byText('Mora').attrs.onClick()
await tick()
assert.deepEqual(edits.at(-1), { piece: 0, index: 5, edit: { type: 'mora', value: undefined } })
// As setas passam pela barra interna, e a nota nova pode entrar dos dois lados dela.
opened = barred
source = readFileSync(barredPath, 'utf8')
await openFile()
action('Partitura')
await tick()
assert.equal(byClass('selected').attrs['data-note'], 0)
await key('ArrowRight')
await tick()
assert(byClass('bar-selected') && !byClass('selected'))
const before = edits.length
await key('ArrowUp')
await tick()
assert(byClass('bar-selected'))
assert.equal(edits.length, before)
await key('Insert')
await tick()
assert.deepEqual(
  { ...commands.at(-1).slot, position: undefined },
  { group: 1, anchor: null, bar: 0, after: true, position: undefined, shape: 'punctum' },
)
opened = barred
await openFile()
await key('ArrowRight')
await key('ArrowRight')
await tick()
assert.equal(byClass('selected').attrs['data-note'], 1)
await key('ArrowLeft')
await tick()
assert(byClass('bar-selected'))
assert(find(a => a.title === 'Trocar divisão · Maior'))
for (const [label, sign] of [['Maior', ':'], ['Menor', ';']]) {
  find(a => a.title === 'Trocar divisão · ' + label).attrs.onClick({})
  await tick(); await tick()
  assert.deepEqual(commands.at(-1).operation, { type: 'replaceDivision', group:1, ordinal:0, sign })
  assert(byClass('bar-selected') && !byClass('selected'))
  assert.equal(find(a => a.title === 'Trocar divisão · ' + label).attrs['aria-pressed'],true)
}
// A paleta contextual mantém acesso explícito a todas as ferramentas.
assert(!find(a => a.title?.startsWith('Inserir Virga')))
byText('Todas as ferramentas').attrs.onClick()
await tick()
opened = barred
await openFile()
await key('ArrowRight')
await tick()
if (!find(a => a.title?.startsWith('Inserir Virga'))) {
  byText('Todas as ferramentas').attrs.onClick()
  await tick()
}
// Com o mouse, o espaço entre a barra e a nota seguinte insere depois da barra.
find((a) => a.title?.startsWith('Inserir Virga')).attrs.onClick({ shiftKey: false })
await tick()
for (const [index, side, expected] of [
  [0, 1, { anchor: 0, after: true, bar: undefined }],
  [1, -1, { anchor: null, after: true, bar: 0 }],
]) {
  const near = point(index)
  near.clientX += side * 25 * scale
  fire('Pointermove', near)
  fire('ClickCapture', near, 0, { stopPropagation() {} })
  await tick()
  const { anchor, after, bar } = commands.at(-1).slot
  assert.deepEqual({ anchor, after, bar }, expected)
  opened = barred
  await openFile()
}
await key('Escape')
// Ctrl+Enter põe a quebra depois da barra que segue a sílaba e desfaz a que já existe.
async function openLines() {
  opened = lines
  source = readFileSync(brokenPath, 'utf8')
  await openFile()
}
const undone = { type: 'removeSign', group: 3, ordinal: 0 }
await openLines()
await key('Enter', { ctrlKey: true })
assert.deepEqual(commands.at(-1).operation, {
  type: 'sign',
  group: 3,
  anchor: null,
  after: false,
  sign: 'z',
})
await openLines()
await key('ArrowRight')
await key('ArrowRight')
await key('Enter', { ctrlKey: true })
assert.deepEqual(commands.at(-1).operation, undone)
// Clicar antes, em cima ou depois da barra põe a quebra depois dela: A(g) (,) B(hz) C(g).
const breakAt = async (index, side = 0) => {
  await openLines()
  find((a) => a.title?.startsWith('Inserir Quebra esticada')).attrs.onClick({ shiftKey: false })
  await tick()
  const near = point(index)
  near.clientX += side * 20 * scale
  fire('Pointermove', near)
  await tick()
  assert(byClass('preview'))
  const hint = byClass('position').text
  fire('ClickCapture', near, 0, { stopPropagation() {} })
  await tick()
  const { type, anchor, after, sign } = commands.at(-1).operation
  assert.deepEqual({ type, after, sign }, { type: 'sign', after: true, sign: 'z' })
  await key('Escape')
  return [anchor, hint.includes('depois da barra')]
}
for (const [index, side] of [[0, -1], [0, 1], [1, -1], [1, 1]])
  assert.deepEqual(await breakAt(index, side), [0, true])
// Longe da barra, a quebra entra depois da sílaba clicada, dos dois lados da nota.
opened = lab
await openFile()
for (const side of [-1, 1]) {
  find((a) => a.title?.startsWith('Inserir Quebra esticada')).attrs.onClick({ shiftKey: false })
  await tick()
  const near = point(2)
  near.clientX += side * 20 * scale
  fire('Pointermove', near)
  fire('ClickCapture', near, 0, { stopPropagation() {} })
  await tick()
  assert.equal(commands.at(-1).operation.anchor, 2)
  await key('Escape')
  opened = structuredClone(lab)
  await openFile()
}
// A faixa, a barra e a moldura dizem o modo em uso. Um clique fora da pauta avisa.
const pressedTool = (label) => find((a) => a['aria-label'] === label).attrs['aria-pressed']
const strip = () => byClass('context-strip').attrs.class
action('Modo de inserção')
await tick()
assert(pressedTool('Inserir') && !pressedTool('Selecionar') && strip().includes('insert'))
assert(byClass('workspace').attrs.class.includes('insert'))
const outside = { ...point(0), clientY: -4000 }
fire('Pointermove', outside)
fire('ClickCapture', outside, 0, { stopPropagation() {} })
await tick()
assert(find((a, n) => n.text?.startsWith('Modo de inserção: clique')))
// Com a Mão, clique e teclado não mudam nada. H usa o comando da barra, Esc volta a selecionar.
await key('h')
await tick()
assert(pressedTool('Mão') && !pressedTool('Inserir') && byClass('viewing'))
const quiet = [commands.length, edits.length]
fire('Pointerdown', point(1))
fire('Pointerup', point(1), 2)
context(1)
await key('ArrowUp')
await key('Delete')
await tick()
assert(!byClass('popup') && !byClass('ranged'))
assert.deepEqual([commands.length, edits.length], quiet)
await key('Escape')
assert(pressedTool('Selecionar') && !byClass('viewing'))
{
  const typing = Object.assign(new Event('keydown', { cancelable: true }), { key: 'h' })
  Object.defineProperty(typing, 'target', { value: new HTMLInputElement() })
  window.dispatchEvent(typing)
  await tick()
}
assert(!pressedTool('Mão'), 'H digitado num campo não ativa a Mão')
action('Mão')
await tick()
assert(pressedTool('Mão'))
await key('Escape')
// Pinça no Windows e Ctrl + rolagem: só a partitura muda de tamanho, e a janela nunca.
const shownZoom = () => Number(find((a) => a.title === 'Restaurar zoom (Ctrl+0)').text.match(/\d+/)[0])
const previousRaf = globalThis.requestAnimationFrame
const previousCancelRaf = globalThis.cancelAnimationFrame
const zoomFrames = new Map()
let zoomFrameId = 0, zoomTime = performance.now()
globalThis.requestAnimationFrame = draw => { zoomFrames.set(++zoomFrameId, draw); return zoomFrameId }
globalThis.cancelAnimationFrame = id => zoomFrames.delete(id)
const zoomFrame = async (dt = 1000/60) => {
  const callbacks = [...zoomFrames.values()]
  zoomFrames.clear()
  zoomTime += dt
  callbacks.forEach(draw => draw(zoomTime))
  await tick()
}
const drainZoom = async () => {
  let frames = 0
  while (zoomFrames.size) {
    assert(++frames < 50, 'animação de zoom não terminou')
    await zoomFrame()
  }
  return frames
}
const sendWheel = (over, deltaY, x = 400 + deltaY) => {
  if (!zoomFrames.size) zoomTime = performance.now()
  document.elementFromPoint = () => over
  const event = Object.assign(new Event('wheel', { cancelable: true }), {
    ctrlKey: true, deltaMode: 0, deltaY, clientX: x, clientY: 300,
  })
  window.dispatchEvent(event)
  assert(event.defaultPrevented)
}
const wheel = async (over, deltaY, settle = true) => {
  sendWheel(over, deltaY)
  if (settle) await drainZoom()
  else await zoomFrame()
  return shownZoom()
}
const pinch = (payload) => {
  const listeners = nativeEvents.get('pinch')
  assert(listeners?.size, 'falta receptor da pinça nativa')
  for (const [id, listener] of listeners)
    listener({ event: 'pinch', id, payload: {x: 385, y: 300, ...payload} })
}
const initialZoom = shownZoom()
const firstNormalZoom = await wheel(byClass('sheet'), -15, false)
assert(firstNormalZoom > initialZoom)
assert(await drainZoom() > 0)
const larger = shownZoom()
assert(larger > firstNormalZoom && larger <= initialZoom * 1.12)
assert.equal(await wheel(body, -90), larger)
assert(await wheel(byClass('sheet'), 400) < larger)
await key('0', { ctrlKey: true })
assert.equal(shownZoom(), 100)
// Mão: ajuste a moldura de rolagem, não a largura do SVG. O zoom
// visual é uma transformação até o fim do gesto ou a saída do modo.
action('Mão')
await tick()
const transientSheet = byClass('sheet')
const transientFrame = byClass('sheet-frame')
const svgWidth = transientSheet.attrs.style.width
const transientHost = byClass('workspace')
const oldSheetRect = transientFrame.getBoundingClientRect
const oldScrollTo = transientHost.scrollTo
transientHost.scrollLeft = 100
transientHost.scrollTop = 300
transientHost.scrollTo = (x, y) => {
  transientHost.scrollLeft = x
  transientHost.scrollTop = y
}
transientFrame.getBoundingClientRect = () => {
  const width = parseFloat(transientFrame.style['--notker-gesture-width']) || parseFloat(byClass('sheet').attrs.style.width)
  const height = parseFloat(transientFrame.style['--notker-gesture-height']) || width * 2
  return { left: 93 - transientHost.scrollLeft, top: -44 - transientHost.scrollTop, width, height }
}
const anchorPoint = { x: 385, y: 300 }
const originalRect = transientFrame.getBoundingClientRect()
const rx = (anchorPoint.x-originalRect.left)/originalRect.width
const ry = (anchorPoint.y-originalRect.top)/originalRect.height
assert.equal(await wheel(transientSheet, -15, false), 100)
const firstWidth = parseFloat(transientFrame.style['--notker-gesture-width'])
const wheelTarget = 920 * (Math.round(100 * Math.exp(0.1) * 10) / 10) / 100
assert(firstWidth > 920 && firstWidth < wheelTarget)
assert.equal(zoomFrames.size, 1)
await zoomFrame()
assert(parseFloat(transientFrame.style['--notker-gesture-width']) > firstWidth)
assert(await drainZoom() > 0, 'um único evento deve gerar vários quadros')
assert.equal(zoomFrames.size, 0, 'não há animação quando chega ao alvo')
const transientWidth = transientFrame.style['--notker-gesture-width']
assert(Math.abs(parseFloat(transientWidth) - wheelTarget) < 1e-8)
assert.equal(transientSheet.attrs.style.width, svgWidth)
assert.equal(+transientFrame.style['--notker-gesture-scale'], parseFloat(transientWidth) / 920)
assert.equal(transientFrame.getAttribute('data-gesture'), '')
const zoomedRect = transientFrame.getBoundingClientRect()
assert(Math.abs(zoomedRect.left + rx * zoomedRect.width - anchorPoint.x) <= 1)
assert(Math.abs(zoomedRect.top + ry * zoomedRect.height - anchorPoint.y) <= 1)
await wheel(transientSheet, -12)
assert(parseFloat(transientFrame.style['--notker-gesture-width']) > parseFloat(transientWidth))
assert.equal(transientSheet.attrs.style.width, svgWidth)
const beforeCommit = transientFrame.getBoundingClientRect()
await key('Escape')
await tick()
assert(shownZoom() > 100 && !byClass('viewing'))
for (const key of ['width', 'height', 'scale'])
  assert.equal(transientFrame.style['--notker-gesture-' + key], undefined)
assert.equal(transientFrame.getAttribute('data-gesture'), null)
assert(parseFloat(byClass('sheet').attrs.style.width) > parseFloat(svgWidth))
const afterCommit = transientFrame.getBoundingClientRect()
assert(Math.abs(afterCommit.width - beforeCommit.width) < 0.01)
assert(Math.abs(afterCommit.height - beforeCommit.height) < 0.01)
assert.equal(afterCommit.left, beforeCommit.left)
assert.equal(afterCommit.top, beforeCommit.top)
// Afastar também muda só a moldura. Sem o clip, a caixa SVG antiga
// poderia manter uma área de rolagem maior que o papel reduzido.
await key('0', { ctrlKey: true })
action('Mão')
await tick()
const shrinkSheet = byClass('sheet')
assert.equal(await wheel(shrinkSheet, 15, false), 100)
assert(+transientFrame.style['--notker-gesture-scale'] < 1)
assert(parseFloat(transientFrame.style['--notker-gesture-width']) < 920)
assert.equal(shrinkSheet.attrs.style.width, '920px')
assert.equal(transientFrame.getAttribute('data-gesture'), '')
await key('Escape')
await tick()
assert.equal(shownZoom(), 91, 'sair do modo deve confirmar o alvo exato, não o filtro')
assert.equal(transientFrame.getAttribute('data-gesture'), null)
assert.equal(zoomFrames.size, 0)

// A mesma fila e filtro para pinça GTK: três amostras no mesmo quadro,
// fim natural com cauda curta, sem salto e sem perder o último valor.
await key('0', { ctrlKey: true })
action('Mão')
await tick()
document.elementFromPoint = () => byClass('sheet')
zoomTime = performance.now()
pinch({ scale: null })
pinch({ scale: 1.08 })
pinch({ scale: 1.18 })
pinch({ scale: 1.3 })
assert.equal(zoomFrames.size, 1)
await zoomFrame()
const pinchWidth = parseFloat(transientFrame.style['--notker-gesture-width'])
assert(pinchWidth > 920 && pinchWidth < 1196)
pinch({ scale: null, end: true })
assert.equal(parseFloat(transientFrame.style['--notker-gesture-width']), pinchWidth)
assert.equal(shownZoom(), 100)
assert(await drainZoom() > 0)
assert.equal(shownZoom(), 130)
assert.equal(transientFrame.getAttribute('data-gesture'), null)
assert.equal(zoomFrames.size, 0)

// A roda também termina sozinha, sem manter o rAF ocioso.
await key('0', { ctrlKey: true })
assert.equal(await wheel(byClass('sheet'), -15), 100)
assert.equal(zoomFrames.size, 0)
await new Promise(resolve => setTimeout(resolve, 200))
await tick()
assert.equal(shownZoom(), 111)
assert.equal(transientFrame.getAttribute('data-gesture'), null)

// Acumulação no alvo, inclusive várias amostras antes de um quadro.
// Saturar e inverter o sentido antes de desenhar não gera zona morta.
await key('0', { ctrlKey: true })
for (let i = 0; i < 20; i++) sendWheel(byClass('sheet'), -22.5, 385)
sendWheel(byClass('sheet'), 15, 385)
assert.equal(zoomFrames.size, 1)
await key('Escape')
await tick()
assert.equal(shownZoom(), 362)
assert.equal(zoomFrames.size, 0)
assert.equal(transientFrame.getAttribute('data-gesture'), null)
globalThis.requestAnimationFrame = previousRaf
globalThis.cancelAnimationFrame = previousCancelRaf
console.log('Pinça e Ctrl + roda: quadros intermediários, âncora, fim natural/forçado, limites e parada da animação verificados.')
transientFrame.getBoundingClientRect = oldSheetRect
transientHost.scrollTo = oldScrollTo
transientHost.scrollLeft = transientHost.scrollTop = 0
await key('0', { ctrlKey: true })
assert.equal(shownZoom(), 100)
// O clique seleciona qualquer elemento. Ctrl acrescenta ou tira, e Shift estende.
const boxes = () => descend(root, (n) => n.attrs.class === 'chosen').length
const clickNote = async (index, extra) => {
  fire('Pointerdown', point(index), 0, extra)
  fire('Pointerup', point(index), 0, extra)
  await tick()
}
const ctrl = { ctrlKey: true }
const shift = { shiftKey: true }
// A faixa, os menus e a busca leem o mesmo registro. A faixa nunca pode
// aplicar a uma nota oculta um comando incompatível com o elemento escolhido.
const checkAvailability = async (tab, id, disabled, reason) => {
  await tabAction(tab)
  const button = ribbonAction(id)
  assert(button, id)
  assert.equal(!!button.attrs.disabled, disabled, id)
  if (disabled) {
    assert(button.attrs['aria-description'], id)
    assert.equal(button.parent.attrs.title, button.attrs.title, id)
    if (reason) assert.equal(button.attrs['aria-description'], reason, id)
    const before = [commands.length, edits.length]
    button.attrs.onClick() // mesmo um evento sintético não executa um comando desabilitado
    await tick()
    assert.deepEqual([commands.length, edits.length], before, id)
  }
}
const blockedNoteActions = async () => {
  for (const id of ['note.up', 'note.down', 'edit.copy', 'edit.cut', 'edit.duplicate', 'note.advanced'])
    await checkAvailability('edit', id, true)
  await checkAvailability('notation', 'notation.shape', true, 'Selecione uma nota na pauta.')
}
opened = structuredClone(lab)
await openFile()
await clickNote(1)
await checkAvailability('edit', 'note.up', false)
await checkAvailability('notation', 'notation.shape', false)
await clickNote(2, shift)
await checkAvailability('edit', 'edit.copy', false)
await checkAvailability('notation', 'notation.shape', false)
await clickKey(null)
await blockedNoteActions()
await checkAvailability('edit', 'edit.delete', true, 'Selecione um elemento para excluir.')
assert(!byClass('selected'))
await checkAvailability('notation', 'notation.insert', false)
// O mesmo motivo e bloqueio chegam ao menu e à busca, sem novos manipuladores.
const reason = 'Selecione uma nota na pauta.'
const menuTrigger = find((a, n) => a['aria-haspopup'] === 'menu' && n.text === 'Editar', byClass('menubar'))
menuTrigger.attrs.onClick({ detail: 1 })
await tick()
const menuUp = find(a => a.title === reason && a['aria-description'] === reason, byClass('menubar'))
assert(menuUp?.attrs.disabled)
menuTrigger.attrs.onClick({ detail: 1 })
await tick()
find(a => a['data-action-id'] === 'help.search').attrs.onClick()
await tick()
find(a => a.role === 'combobox', byClass('palette')).attrs['onUpdate:modelValue']('Subir a altura')
await tick()
const unavailable = find(a => a.role === 'option' && a['aria-disabled'], byClass('palette'))
assert.equal(unavailable?.attrs['aria-description'], reason)
unavailable.attrs.onClick()
await tick()
assert(byClass('palette'))
byClass('palette').attrs.onKeydown({ key: 'Escape', preventDefault() {}, stopPropagation() {} })
await tick()
const noSelection = [commands.length, edits.length]
for (const code of ['ArrowUp', 'Insert', 'Delete']) await key(code)
await key('c', ctrl)
await key('x', ctrl)
assert.deepEqual([commands.length, edits.length], noSelection)
await clickKey('lyric:1')
await blockedNoteActions()
await checkAvailability('lyrics', 'lyrics.edit', false)
await checkAvailability('edit', 'edit.delete', false)
await checkAvailability('notation', 'note.insertAfter', true)
await checkAvailability('nabc', 'nabc.edit', true)
const textOnly = [commands.length, edits.length]
await key('c', ctrl)
await key('d', ctrl)
await key('v', ctrl)
assert.deepEqual([commands.length, edits.length], textOnly)
opened = barred
await openFile()
await clickNote(0)
await key('ArrowRight')
assert(byClass('bar-selected'))
await blockedNoteActions()
await checkAvailability('edit', 'edit.delete', false)
await checkAvailability('notation', 'note.insertAfter', false)
await checkAvailability('lyrics', 'lyrics.edit', true)
assert(byClass('bar-selected'))
opened = nabc
await openFile()
const ancientKey = find(a => a['data-erase']?.startsWith('nabc:'))?.attrs['data-erase']
assert(ancientKey, 'neuma visível na pauta')
await clickKey(ancientKey)
assert(byClass('nabc-mode'), 'clique no neuma abre diretamente o editor NABC')
assert.equal(find((a,n) => n.type==='button' && n.text==='Editar',byClass('nabc-mode')).attrs['aria-pressed'],true)
await blockedNoteActions()
await checkAvailability('nabc', 'nabc.edit', false)
ribbonAction('nabc.edit').attrs.onClick()
await tick()
assert(byClass('nabc-mode'))
await checkAvailability('edit', 'edit.delete', false)
assert(!byClass('selected'))
await clickKey(null)
assert(find((a, n) => n.text === 'Selecione um neuma antigo na pauta para editar.'))
await checkAvailability('nabc', 'nabc.edit', true)
// Sair do NABC por um clique na clave mostra só sua família, sem mudar o documento.
const beforeContext = commands.length
await clickKey('control:0:0')
assert(!byClass('nabc-mode'))
assert(find(a=>a['data-section']==='Claves e quebras'))
assert(!find(a=>a['data-section']==='Neumas simples'))
assert(!find(a=>a['data-section']==='Divisões'))
byText('Todas as ferramentas').attrs.onClick()
await tick()
assert(find(a=>a['data-section']==='Neumas simples'))
await clickNote(0)
assert(find(a=>a['data-section']==='Neumas simples'))
assert(!find(a=>a['data-section']==='Claves e quebras'))
assert.equal(commands.length,beforeContext)
// A clave permanece selecionada após cada revisão; limites não alteram notas.
opened = structuredClone(nabc)
await openFile()
await clickKey('control:0:0')
const clefStart = opened.groups[0].symbols.find(s=>s.kind==='clef').line
const clefBefore = commands.length
for(let line=clefStart-1;line>=1;line--){
  await key('ArrowDown')
  await tick()
  assert.equal(commands.at(-1).operation.type,'replaceSign')
  assert.equal(Number(commands.at(-1).operation.sign.at(-1)),line)
  assert(!byClass('selected') && boxes()>=1)
}
const atBottom = commands.length
await key('ArrowDown')
assert.equal(commands.length,atBottom)
assert.equal(atBottom-clefBefore,clefStart-1)
await key('ArrowUp')
assert.equal(Number(commands.at(-1).operation.sign.at(-1)),2)
const lineChoice = find(a=>a['aria-label']==='Linha da clave')
assert(lineChoice)
lineChoice.attrs.onChange({target:{value:'4'}})
await tick()
assert.equal(Number(commands.at(-1).operation.sign.at(-1)),4)
await key('ArrowUp')
assert.equal(Number(commands.at(-1).operation.sign.at(-1)),4)
const chooseF = find(a=>a.title==='Trocar sinal · Clave de fá')
assert(chooseF)
chooseF.attrs.onClick({})
await tick()
assert.deepEqual(commands.at(-1).operation,{type:'replaceSign',group:0,ordinal:0,sign:'f4'})
assert(!byClass('selected') && boxes()>=1)
const controlScore = structuredClone(lines)
controlScore.groups[3].symbols.unshift({kind:'clef',key:'f',line:3,flat:false})
controlScore.groups[1].symbols.unshift({kind:'accidental',sign:'x',position:'g'})
opened = controlScore
await openFile()
await clickKey('control:3:0')
await key('ArrowDown')
assert.deepEqual(commands.at(-1).operation,{type:'replaceSign',group:3,ordinal:0,sign:'f2'})
assert.equal(opened.groups[0].symbols[0].line,4,'não altera a clave de abertura')
await clickKey('control:1:0')
find(a=>a.title==='Trocar sinal · Bequadro').attrs.onClick({})
await tick()
assert.deepEqual(commands.at(-1).operation,{type:'replaceSign',group:1,ordinal:0,sign:'gy'})
await clickKey('control:3:1')
find(a=>a.title==='Trocar sinal · Quebra sem esticar').attrs.onClick({})
await tick()
assert.deepEqual(commands.at(-1).operation,{type:'replaceSign',group:3,ordinal:1,sign:'Z'})
await tabAction('home')
opened = structuredClone(lab)
await openFile()
await clickKey('lyric:1')
assert(boxes() >= 1 && !byClass('selected') && !byClass('inline-lyric'))
assert(find(a=>a['data-section']==='element'))
assert(!find(a=>a['data-section']==='Neumas simples'))
// Sem nota selecionada, as setas não mudam a melodia.
let quietly = [commands.length, edits.length]
await key('ArrowUp')
await key('Insert')
assert.deepEqual([commands.length, edits.length], quietly)
fire('Dblclick', { clientX: 5, clientY: 5 })
await tick()
assert(byClass('inline-lyric'))
byClass('inline-back').attrs.onPointerdown({ target: 1, currentTarget: 1 })
await tick()
await clickKey('lyric:1')
await clickKey('lyric:2', ctrl)
const two = boxes()
await clickKey('lyric:2', ctrl)
assert(boxes() < two)
await clickKey('lyric:3', shift)
assert(boxes() >= 3 && !ranged(0))
// Texto e nota saem juntos, em uma só revisão, depois de confirmar.
await clickKey('lyric:1')
await clickNote(2, ctrl)
assert(ranged(2) && !ranged(1) && boxes() >= 1)
await key('Delete')
assert(find((a) => a.role === 'alertdialog'))
quietly = commands.length
find((a, n) => n.type === 'button' && n.text?.trim() === 'Excluir', find((a) => a.role === 'alertdialog')).attrs.onClick()
await tick()
assert.equal(commands.length, quietly + 1)
assert.deepEqual(commands.at(-1).notes, [2])
assert.deepEqual(commands.at(-1).operations.map((o) => [o.type, o.group]), [['eraseText', 1]])
// Só textos: Delete apaga sem perguntar.
opened = structuredClone(lab)
await openFile()
await clickKey('lyric:1')
await clickKey('lyric:2', ctrl)
await key('Delete')
assert(!find((a) => a.role === 'alertdialog'))
assert.deepEqual(commands.at(-1).operations.map((o) => o.group), [2, 1])
// Notas avulsas mudam juntas. Notas vizinhas viram um trecho comum.
opened = structuredClone(lab)
await openFile()
await clickNote(0)
await clickNote(2, ctrl)
assert(ranged(0) && !ranged(1) && ranged(2))
await key('ArrowUp')
assert.deepEqual(commands.at(-1).notes, [0, 2])
assert.deepEqual(commands.at(-1).action, { type: 'transpose', delta: 1 })
quietly = commands.length
await key('c', ctrl)
assert.equal(commands.length, quietly)
await clickNote(1, ctrl)
assert(ranged(0) && ranged(1) && ranged(2))
await key('c', ctrl)
assert.deepEqual([commands.at(-1).first, commands.at(-1).last, commands.at(-1).notes], [0, 2, undefined])
await clickNote(0)
await clickNote(2, shift)
assert(ranged(0) && ranged(1) && ranged(2) && !ranged(3))
// A folha que ainda desliza não cancela o clique, só um arrasto em curso.
fire('Pointerdown', point(3))
window.dispatchEvent(new Event('scroll'))
fire('Pointerup', point(3))
await tick()
assert.equal(byClass('selected').attrs['data-note'], 3)
quietly = edits.length
fire('Pointerdown', point(3))
fire('Pointermove', point(3), 1)
window.dispatchEvent(new Event('scroll'))
fire('Pointerup', point(3), 1)
await tick()
assert.equal(edits.length, quietly)
// Um gesto que perdeu o fim não trava os seguintes: nem o da nota, nem o do retângulo.
fire('Pointerdown', point(3))
await clickNote(1)
assert.equal(byClass('selected').attrs['data-note'], 1)
fire('Pointerdown', { clientX: 5, clientY: 5 })
await clickKey('lyric:2')
assert(boxes() >= 1)
await clickNote(1)
await clickNote(2, shift)
// O menu do WebKit só abre em campos de texto.
const menuAt = (field) => {
  const event = new Event('contextmenu', { cancelable: true })
  Object.defineProperty(event, 'target', { value: { closest: () => field } })
  window.dispatchEvent(event)
  return event.defaultPrevented
}
assert(menuAt(null) && !menuAt({}))
// Um clique no vazio desfaz a seleção.
await clickKey(null)
assert(!ranged(1) && !boxes())
// Um clique no ↵ seleciona a quebra. Delete ou a borracha a desfazem, sem apagar notas.
const pressBreak = () =>
  byClass('break-marker').attrs.onPointerdown({ button: 0, stopPropagation() {} })
await openLines()
pressBreak()
await tick()
assert(byClass('break-selected') && !byClass('selected'))
const beforeBreak = commands.length
await key('Insert')
assert.equal(commands.length, beforeBreak)
await key('Delete')
assert.deepEqual(commands.at(-1).operation, undone)
await openLines()
action('Borracha')
await tick()
const beforeErase = [commands.length, edits.length]
pressBreak()
fire('ClickCapture', point(1), 0, { stopPropagation() {} })
await tick()
assert.deepEqual(commands.at(-1).operation, undone)
assert.deepEqual([commands.length - 1, edits.length], beforeErase)
await key('Escape')
// A borracha apaga só o elemento clicado: a letra, o título ou a nota.
await openLines()
action('Borracha')
await tick()
for (const [key, check] of [
  ['lyric:1', () => assert.equal(commands.at(-1).operation.type, 'eraseText')],
  ['mora:0', () => assert.deepEqual(commands.at(-1).operation, { type: 'eraseMark', index: 0, kind: 'mora' })],
  ['mode', () => assert.deepEqual(commands.at(-1).changes, [{ name: 'mode', value: null }])],
]) {
  const target = { closest: () => ({ getAttribute: () => key }) }
  fire('ClickCapture', point(1), 0, { target, stopPropagation() {} })
  await tick()
  check()
}
assert(find((a) => a['data-erase'] === 'lyric:1'))
await key('Escape')
// A capitular é um elemento só dela: selecionar mostra o comando, e tirá-la não muda o texto.
await openLines()
const initialMenu = () => find((a) => a.role === 'dialog' && a['aria-label'] === 'Capitular')
const capital = () => find((a) => a['data-erase'] === 'initial')
assert(capital() && !initialMenu())
await clickKey('initial')
assert(!initialMenu())
find(a=>a['data-action-id']==='lyrics.initial',find(a=>a['data-section']==='element')).attrs.onClick()
await tick()
assert(initialMenu())
const letterField = find((a) => a['aria-label'] === 'Letra da capitular', initialMenu())
letterField.attrs.onChange({ target: { value: 'E' } })
await tick()
assert.match(commands.at(-1).changes[0].lyric, /^E/)
const withoutText = commands.length
assert(initialMenu())
const dump = (n) => n.type + (n.text ?? '') + n.children.map(dump).join('')
find((a, n) => n.type === 'button' && dump(n).includes('Tirar a capitular'), initialMenu()).attrs.onClick()
await tick()
assert(!capital() && !initialMenu())
// Muda só esta partitura, em uma revisão que Ctrl+Z desfaz. O estilo geral fica como estava.
assert.equal(commands.length, withoutText + 1)
assert.equal(commands.at(-1).changes.length, 1)
assert.equal(JSON.parse(commands.at(-1).changes[0].value).initialLines, '0')
await key('z', { ctrlKey: true })
assert(capital())
await openLines()
assert(capital())
// Com outros elementos selecionados, tudo sai em uma revisão só.
await clickKey('lyric:1')
await clickKey('initial', ctrl)
const together = commands.length
await key('Delete')
assert.equal(commands.length, together + 1)
assert.equal(commands.at(-1).operations.length, 1)
assert.equal(commands.at(-1).headers[0].name, 'notker-style')
await openLines()
// O título novo é gravado e passa a aparecer. O estilo pode ficar na partitura.
await openLines()
byClass('title-hint').attrs.onClick()
await tick()
const titleField = find((a, n) => n.type === 'input' && a.placeholder?.includes('Kyrie'), titleForm())
titleField.attrs['onUpdate:modelValue']('Puer natus')
await tick()
titleForm().attrs.onSubmit({ preventDefault() {} })
await tick()
assert.deepEqual(commands.at(-1).changes, [{ name: 'name', value: 'Puer natus' }])
assert(!titleForm())
assert(find((a) => a.class === 'heading'))
const appearance = find((a) => a['aria-label'] === 'Aparência')
;(appearance ?? byText('Aparência')).attrs.onClick()
await tick()
const keep = find((a, n) => n.type === 'input' && a.type === 'checkbox', byClass('own'))
keep.attrs.onChange({ target: { checked: true } })
await tick()
assert.equal(commands.at(-1).changes[0].name, 'notker-style')
assert.equal(JSON.parse(commands.at(-1).changes[0].value).title, true)
byText('Paletas').attrs.onClick()
await tick()
await openLines()
// Salvar usa o arquivo aberto. Só "Salvar como" pede sempre um destino.
await key('s', { ctrlKey: true })
await tick()
assert.deepEqual(commands.at(-1), { format: 'gabc', name: lines.title + '.gabc', choose: false })
await key('S', { ctrlKey: true, shiftKey: true })
await tick()
assert.deepEqual(commands.at(-1), { format: 'gabc', name: 'salvo.gabc', choose: true })
// Os atalhos de arquivo valem também com o foco em um campo, que antes entrega o que tem.
const pressIn = async (name, target, extra = { ctrlKey: true }) => {
  const event = Object.assign(new Event('keydown', { cancelable: true }), { key: name, ...extra })
  Object.defineProperty(event, 'target', { value: target })
  window.dispatchEvent(event)
  for (let i = 0; i < 4; i++) await tick()
  return event.defaultPrevented
}
const control = (kind, type) => {
  const log = []
  return Object.assign(new kind(), {
    type,
    log,
    isConnected: true,
    blur: () => log.push('blur'),
    focus: () => log.push('focus'),
  })
}
for (const field of [
  control(HTMLInputElement, 'range'),
  control(HTMLInputElement, 'checkbox'),
  control(HTMLInputElement, 'text'),
  control(HTMLSelectElement, 'select-one'),
]) {
  const before = commands.length
  assert(await pressIn('s', field))
  assert.equal(commands.length, before + 1, field.type)
  assert.equal(commands.at(-1).choose, false)
  assert.deepEqual(field.log, ['blur', 'focus'])
}
// Ctrl+Z desfaz na peça a partir de um controle, mas em um campo de texto é do próprio campo.
assert(await pressIn('z', control(HTMLInputElement, 'range')))
assert(!(await pressIn('z', control(HTMLInputElement, 'text'))))
// Um GABC com erro não é salvo, e o aviso diz por quê.
await openLines()
action('Dividido')
await tick()
await tick()
const codeField = () => find((a, n) => n.type === 'textarea' && a['aria-label']?.includes('GABC'))
const typeCode = async (value) => {
  const field = codeField()
  field.value = value
  field.attrs.onInput({ target: field, currentTarget: field })
  await tick()
}
const toast = () => find((a) => a.role === 'alert' && a.class?.includes('sc-toast'))
// A lista deve aparecer ao digitar no campo NABC mesmo com o rascunho incompleto.
{
  const el=codeField()
  const text='nabc-lines: 2;\n%%\n(c4) A(h|'
  el.setSelectionRange(text.length,text.length)
  await typeCode(text)
  const first = () => find(a=>a.role==='option' && a['aria-selected'])
  assert(first(), 'NABC automático')
  assert(find((a,n)=>n.type==='svg',first()),'desenho na sugestão')
  const press=(key,extra={})=>el.attrs.onKeydown({key,currentTarget:el,target:el,preventDefault(){},stopPropagation(){},...extra})
  press('Escape')
  await tick()
  assert(!first())
  el.setSelectionRange(text.length,text.length)
  press(' ',{ctrlKey:true,code:'Space'})
  await tick()
  assert(first(),'Ctrl+Espaço no NABC')
  press('Tab')
  await tick()
  assert(!first())
  assert(el.attrs.value.startsWith(text) && el.attrs.value.length>text.length)
}
await typeCode('%%\n(c4) A(')
let unsaved = commands.length
await key('s', { ctrlKey: true })
await tick()
assert.equal(commands.length, unsaved)
assert(toast() && find((a, n) => n.text?.includes?.('Não foi salvo: corrija o GABC')))
await typeCode(readFileSync(brokenPath, 'utf8'))
await new Promise((resolve) => setTimeout(resolve, 500))
await tick()
assert(!toast())
await key('s', { ctrlKey: true })
await tick()
assert.equal(commands.length, unsaved + 1)
action('Partitura')
await tick()
// Salvar leva a tradução para a peça e não fecha a faixa, mesmo com nome novo.
const translateAs = async (text) => {
  if (!byClass('text-panel')) action('Texto')
  await tick()
  labelled('Tradução em sílabas').attrs['onUpdate:modelValue'](text)
  await tick()
}
document.body = {}
opened = structuredClone(study)
await key('Escape')
await openFile()
await translateAs('Es-tre-la')
savedName = 'outro.gabc'
unsaved = commands.length
labelled('Tradução em sílabas').parent.attrs.onKeydown(
  Object.assign(new Event('keydown', { cancelable: true }), { key: 's', ctrlKey: true }),
)
for (let i = 0; i < 4; i++) await tick()
assert.equal(commands.length, unsaved + 2)
assert(commands.at(-2).changes[0].lyric.endsWith('[Es-]'))
assert.equal(commands.at(-1).choose, false)
assert(byClass('text-panel'))
// Um sinal que o GABC não aceita impede de salvar, com aviso.
await translateAs('Es(tre')
unsaved = commands.length
await key('s', { ctrlKey: true })
await tick()
assert.equal(commands.length, unsaved)
assert(find((a, n) => n.text?.includes?.('retire o sinal (')))
// Abrir outra peça pergunta: cancelar mantém o texto, salvar grava antes, descartar segue.
await translateAs('As-tro-s')
const leave = async (reply) => {
  answer = reply
  const before = [asked.length, commands.length]
  await openFile()
  for (let i = 0; i < 6; i++) await tick()
  return [asked.length - before[0], commands.length - before[1]]
}
assert.deepEqual(await leave('cancel'), [1, 0])
assert.deepEqual(asked.at(-1), { save: true })
assert(byClass('text-panel'))
// Se a escolha do arquivo for cancelada, nada é aberto.
savedName = undefined
await leave('save')
assert(byClass('text-panel'))
await translateAs('Es-tre-las')
savedName = 'salvo.gabc'
assert.deepEqual(await leave('save'), [1, 2])
// A peça nova não herda o texto da anterior.
const translationText = () => labelled('Tradução em sílabas').value
assert.notEqual(translationText(), 'Es-tre-las')
await translateAs('Es-tre-la')
assert.deepEqual(await leave('discard'), [1, 0])
assert.notEqual(translationText(), 'Es-tre-la')
// O logo também pergunta: cancelar fica na peça, descartar vai à tela inicial.
await translateAs('Es-tre-la')
const goHome = async (reply) => {
  answer = reply
  const before = asked.length
  await find((a) => a['aria-label'] === 'Tela inicial').attrs.onClick()
  for (let i = 0; i < 4; i++) await tick()
  return asked.length - before
}
const firstCard = () => find((a) => a.class === 'card primary')
assert.equal(await goHome('cancel'), 1)
assert(!firstCard() && translationText() === 'Es-tre-la')
assert.equal(await goHome('discard'), 1)
assert(firstCard() && !byClass('text-panel'))
firstCard().attrs.onClick()
await tick()
find(a => a['data-start'] === 'blank').attrs.onClick()
for (let i = 0; i < 4; i++) await tick()
assert(!firstCard())
// Com uma nota escolhida, a paleta muda a forma dela. Sem escolha, com Shift ou já inserindo, insere.
opened = structuredClone(lab)
answer = 'discard'
await openFile()
for (let i = 0; i < 4; i++) await tick()
action('Partitura')
await tick()
if (byClass('rail')) action('Neumas simples')
else byText('Paletas').attrs.onClick()
await tick()
if (!shapeButton('Virga')) {
  find((a, n) => a.class === 'heading' && descend(n, (c) => c.text?.includes?.('Neumas simples')).length).attrs.onClick()
  await tick()
}
const chooseShape = async (label, shiftKey = false) => {
  shapeButton(label).attrs.onClick({ shiftKey })
  await tick()
}
const inserting = () => find((a) => a.class?.includes?.('context-strip')).attrs.class.includes('insert')
assert(shapeButton('Virga').attrs.title.startsWith('Inserir'))
fire('Pointerdown', point(1))
fire('Pointerup', point(1))
await tick()
assert.equal(byClass('selected').attrs['data-note'], 1)
assert(shapeButton('Virga').attrs.title.startsWith('Mudar a nota selecionada para'))
let shapes = edits.length
const now = Object.keys({ Punctum: 1, Virga: 1 }).find((label) => shapeButton(label).attrs['aria-pressed'])
if (now) await chooseShape(now)
assert.equal(edits.length, shapes)
await chooseShape(now === 'Virga' ? 'Punctum' : 'Virga')
assert.equal(edits.length, shapes + 1)
assert.deepEqual(
  { index: edits.at(-1).index, edit: edits.at(-1).edit },
  { index: 1, edit: { type: 'shape', value: { shape: now === 'Virga' ? 'punctum' : 'virga' } } },
)
assert(!inserting())
await chooseShape('Quilisma', true)
assert(inserting())
await chooseShape('Virga')
assert(inserting())
assert.equal(edits.length, shapes + 1)
await key('Escape')
assert(!inserting())
await chooseShape('Virga')
assert(inserting())
assert.equal(edits.length, shapes + 1)
await key('Escape')
// A vista Moderna só mostra: nada da edição fica à mão, e as opções redesenham a peça.
action('Moderna')
for (let i = 0; i < 4; i++) await tick()
assert.equal(modernCalls.length, 1)
assert.deepEqual({ ...modernCalls[0].options }, { modern: 'treble', transpose: 0, ictus: true })
assert.equal(byClass('modern-page').attrs.innerHTML, '<svg></svg>')
assert(!byClass('rail') && !labelled('Inserir') && !labelled('Borracha'))
const untouched = [edits.length, commands.length]
await key('Delete')
await key('ArrowUp')
assert.deepEqual([edits.length, commands.length], untouched)
action('Transpor um semitom acima')
await tick()
action('Transpor um semitom acima')
for (let i = 0; i < 4; i++) await tick()
assert.equal(modernCalls.at(-1).options.transpose, 2)
// O tom sempre parte da primeira nota, mesmo com a segunda nota selecionada.
const pitchSelect = () => labelled('Primeira nota')
const pitchOption = (shift) => pitchSelect().children.find((n) => n.attrs.value === shift).text
assert.equal(pitchSelect().attrs.value, 2)
assert.equal(pitchOption(0), 'Sol 4 (orig.)')
assert.equal(pitchOption(-1), 'Fá♯ 4 (-1)')
assert.equal(pitchOption(1), 'Lá♭ 4 (+1)')
assert.equal(pitchOption(2), 'Lá 4 (+2)')
assert.equal(pitchOption(-12), 'Sol 3 (-12)')
assert.equal(pitchOption(12), 'Sol 5 (+12)')
const checkSound = async (frequency) => {
  action('Voltar ao início')
  await tick()
  action('Reproduzir (')
  await tick()
  assert(Math.abs(tones.at(-1) - frequency) < 0.1, tones.at(-1))
  action('Pausar (')
  await tick()
}
await checkSound(440)
pitchSelect().attrs.onChange({ target: { value: '-2' } })
await tick()
assert.equal(modernCalls.at(-1).options.transpose, -2)
await checkSound(349.23)
await menuItem('Ouvir', 'Voltar à altura original')
assert.equal(modernCalls.at(-1).options.transpose, 0)
assert.deepEqual([edits.length, commands.length], untouched)
pitchSelect().attrs.onChange({ target: { value: '2' } })
await tick()
labelled('Clave').attrs.onChange({ target: { value: 'bass' } })
for (let i = 0; i < 4; i++) await tick()
assert.deepEqual({ ...modernCalls.at(-1).options }, { modern: 'bass', transpose: 2, ictus: true })
await checkSound(220)
// Uma peça que começa em fá abre na clave de fá, mesmo depois de escolher sol.
labelled('Clave').attrs.onChange({ target: { value: 'treble' } })
await tick()
const openInModern = async (page) => {
  opened = page
  await openFile()
  for (let i = 0; i < 4; i++) await tick()
}
await openInModern(bass)
assert.equal(modernCalls.at(-1).options.modern, 'bass')
assert.equal(pitchSelect().attrs.value, 0)
assert.equal(pitchOption(0), 'Fá 3 (orig.)')
await checkSound(174.61)
labelled('Clave').attrs.onChange({ target: { value: 'treble8' } })
await tick()
assert.equal(modernCalls.at(-1).options.modern, 'treble8')
await openInModern(lab)
assert.equal(modernCalls.at(-1).options.modern, 'treble')
action('Partitura')
await tick()
assert(!byClass('modern-page'))
action('Texto')
await tick()
// A letra é um texto só: a folha a mostra ao escrever, e sair do campo grava.
const lyricText = () => labelled('Letra em sílabas')
const writeLyrics = async (value) => {
  lyricText().attrs['onUpdate:modelValue'](value)
  await tick()
}
const reopen = async () => {
  opened = structuredClone(lab)
  answer = 'discard'
  await openFile()
  for (let i = 0; i < 4; i++) await tick()
}
const leaveLyrics = async () => {
  lyricText().attrs.onBlur()
  for (let i = 0; i < 4; i++) await tick()
}
await reopen()
const wholeLyric = lyricText().value
assert(wholeLyric.includes('-'), wholeLyric)
let lyricsBefore = commands.length
await leaveLyrics()
assert.equal(commands.length, lyricsBefore)
await writeLyrics(wholeLyric.replace(/^[^\s-]+/, 'Lux'))
assert.equal(commands.length, lyricsBefore)
await leaveLyrics()
assert.equal(commands.length, lyricsBefore + 1)
assert.equal(commands.at(-1).changes.length, 1)
assert.equal(commands.at(-1).changes[0].lyric, 'Lux')
// Um sinal inválido ou sílabas a mais impedem de salvar, com aviso, e o texto continua no campo.
for (const [text, warning] of [['K(y', 'retire o sinal ( da letra'], ['a '.repeat(400), 'a mais que a pauta']]) {
  await reopen()
  await writeLyrics(text)
  lyricsBefore = commands.length
  await key('s', ctrl)
  await tick()
  assert.equal(commands.length, lyricsBefore)
  assert(find((a, n) => n.text?.includes?.(warning)), warning)
  assert.equal(lyricText().value, text)
}
await reopen()
await writeLyrics(wholeLyric.replace(/^[^\s-]+/, 'Pax'))
lyricsBefore = commands.length
await key('s', ctrl)
for (let i = 0; i < 4; i++) await tick()
assert.equal(commands.length, lyricsBefore + 2)
assert.equal(commands.at(-2).changes[0].lyric, 'Pax')
// Ctrl+L leva à vista Texto, e abrir uma aba do painel volta à Partitura.
action('Partitura')
await tick()
assert(!byClass('text-panel'))
await key('l', ctrl)
await tick()
assert(byClass('text-panel'))
await menuItem('Exibir', 'Aparência')
assert(!byClass('text-panel') && byText('Paletas'))
// Clicar fora guarda a sílaba escrita na pauta.
await openLines()
await key('F2')
await tick()
assert(byClass('inline-lyric'))
labelled('Sílaba na pauta').attrs['onUpdate:modelValue']('Nova')
await tick()
byClass('inline-back').attrs.onPointerdown({ target: 1, currentTarget: 1 })
await tick()
assert.equal(commands.at(-1).changes[0].lyric, 'Nova')
assert(!byClass('inline-lyric'))
// Nas janelas, clicar fora só fecha se nada mudou.
await openLines()
const clickOutside = async () => {
  find((a) => a.class === 'overlay sc-backdrop').attrs.onPointerdown({ target: 1, currentTarget: 1 })
  await tick()
}
await openTitle()
await clickOutside()
assert(!titleForm())
await openTitle()
find((a, n) => n.type === 'input' && a.placeholder?.includes('Kyrie'), titleForm()).attrs['onUpdate:modelValue']('Outro')
await tick()
await clickOutside()
assert(titleForm() && find((a, n) => n.text?.includes?.('Há mudanças não aplicadas')))
byText('Cancelar').attrs.onClick()
await tick()
await key('T', { ctrlKey: true, shiftKey: true })
const annotationForm = () => labelled('Anotações GABC')
assert(annotationForm())
find((a, n) => n.type === 'input' && a.placeholder === 'Ex.: Senhor', annotationForm()).attrs['onUpdate:modelValue']('Pai')
await tick()
await clickOutside()
assert(annotationForm())
byText('Cancelar').attrs.onClick()
await tick()
assert(!annotationForm())
savedName = 'salvo.gabc'
// Limpar um campo o retira do arquivo, e um nome vazio volta ao provisório. Só escrever um
// título marca a caixa que o mostra.
opened = { ...structuredClone(lines), headers: [['name', 'Kyrie'], ['mode', '8']] }
await openFile()
const modelOf = (test) => find((a, n) => n.type === 'input' && test(a), titleForm()).attrs
const writeField = async (example, value) => {
  modelOf((a) => a.placeholder?.includes(example))['onUpdate:modelValue'](value)
  await tick()
}
const previewOff = () => find((a) => a.class?.split(' ')[0] === 'preview', titleForm()).attrs.class.includes('off')
const submitTitle = async () => {
  titleForm().attrs.onSubmit({ preventDefault() {} })
  await tick()
}
await openTitle()
const startedOff = previewOff()
await key('Escape')
byText('Cancelar').attrs.onClick()
await tick()
await key('M', { ctrlKey: true, shiftKey: true })
assert.equal(previewOff(), startedOff)
await writeField('De 1 a 8', '')
await writeField('Kyrie', '')
assert.equal(previewOff(), startedOff)
await submitTitle()
assert.deepEqual(commands.at(-1).changes, [
  { name: 'name', value: 'Sem título' },
  { name: 'mode', value: null },
])
opened = { ...structuredClone(lines), headers: [['name', 'Kyrie']] }
await openFile()
await openTitle()
await writeField('Kyrie', 'Gloria')
assert(!previewOff())
byText('Cancelar').attrs.onClick()
await tick()
// O zoom escolhido fica ao trocar de vista. Outra peça volta à largura da janela.
await openLines()
const fitZoom = shownZoom()
await key('=', { ctrlKey: true })
const picked = shownZoom()
assert(picked > fitZoom)
for (const name of ['Dividido', 'Partitura']) {
  action(name)
  for (let i = 0; i < 4; i++) await tick()
  assert.equal(shownZoom(), picked, name)
}
await openLines()
assert.equal(shownZoom(), fitZoom)
// O menu diz se a quebra será posta ou desfeita, e vale para a sílaba clicada: A(g) (,) B(hz) C(g).
const breakItem = () => find((a, n) => n.type === 'button' && /uebra de linha/.test(dump(n)), byClass('popup'))
context(0)
await tick()
assert.match(dump(breakItem()), /Quebra de linha aqui/)
await key('Escape')
breakItem().attrs.onClick()
await tick()
assert.equal(commands.at(-1).operation.sign, 'z')
await openLines()
context(1)
await tick()
assert.match(dump(breakItem()), /Desfazer a quebra de linha/)
breakItem().attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, undone)
// Em uma área vazia da sílaba B, com A ainda selecionada, o menu é o de B.
await openLines()
await clickNote(0)
find((a) => a['data-group'] === 3).attrs.onContextmenu({ preventDefault() {}, stopPropagation() {}, ...point(1) })
await tick()
assert.equal(byClass('selected').attrs['data-note'], 0)
assert.match(dump(breakItem()), /Desfazer a quebra de linha/)
breakItem().attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, undone)
// Shift + clique em uma divisão a põe depois da nota atual. Sem Shift, só escolhe a ferramenta.
await openLines()
if (byClass('rail')) action('Divisões')
else byText('Paletas').attrs.onClick()
await tick()
const division = (label) => find((a) => a.title?.startsWith('Inserir ' + label))
if (!division('Menor')) byText('Divisões').attrs.onClick()
if (!division('Vírgula')) byText('Divisões complementares').attrs.onClick()
await tick()
for (const [label, sign] of [['Menor', ';'], ['Vírgula', '`']]) {
  await openLines()
  const shift = commands.length
  division(label).attrs.onClick({ shiftKey: true })
  await tick()
  assert.equal(commands.length, shift + 1)
  assert.deepEqual(commands.at(-1).operation, { type: 'sign', group: 1, anchor: 0, after: true, sign })
  division(label).attrs.onClick({ shiftKey: false })
  await tick()
  assert.equal(commands.length, shift + 1)
}
await key('Escape')
// A confirmação lista as sílabas de todas as notas que saem, mesmo separadas.
await openLines()
await clickNote(0)
await clickNote(2, ctrl)
await key('Delete')
assert.equal(byClass('affected').text.trim(), 'A · C')
byText('Cancelar').attrs.onClick()
await tick()
await openLines()
// Espaço aciona o botão alcançado com Tab. Depois de um clique, toca a peça.
for (const tab of [true, false]) {
  if (tab) await key('Tab')
  else window.dispatchEvent(new Event('pointerdown'))
  const press = Object.assign(new Event('keydown', { cancelable: true }), { key: ' ' })
  const button = Object.assign(new HTMLElement(), { matches: () => true })
  Object.defineProperty(press, 'target', { value: button })
  window.dispatchEvent(press)
  await tick()
  assert.equal(press.defaultPrevented, !tab)
}
await key(' ')
// A busca da paleta ignora acentos.
const paletteSearch = find((a) => a['aria-label'] === 'Buscar nas paletas')
for (const [query, title] of [
  ['minima', 'Inserir Mínima'],
  ['clave de do', 'Inserir Clave de dó'],
]) {
  paletteSearch.attrs['onUpdate:modelValue'](query)
  await tick()
  assert(
    find((a) => a.title?.startsWith(title)),
    query,
  )
}
paletteSearch.attrs['onUpdate:modelValue']('')
await tick()
// A nota selecionada é anunciada fora da pauta.
await key('ArrowLeft')
assert.match(byClass('sr-only').text, /^Nota \d+ de \d+: .+, .+/)
// Um erro espera ser fechado, pode ser relatado e some na operação seguinte.
const alert = () => find((a) => a.role === 'alert' && a.class?.includes('sc-toast'))
saveError = 'disco cheio'
await key('s', { ctrlKey: true })
await tick()
assert(alert())
find((a) => a['aria-label'] === 'Fechar aviso').attrs.onClick()
await tick()
assert(!alert())
await key('s', { ctrlKey: true })
await tick()
saveError = undefined
await key('s', { ctrlKey: true })
await tick()
assert(!alert())
saveError = 'disco cheio'
await key('s', { ctrlKey: true })
await tick()
byText('Relatar').attrs.onClick()
await tick()
assert(find((a) => a['aria-labelledby'] === 'feedback-title'))
assert(!alert())
assert(find((a, n) => n.type === 'pre' && n.text?.includes('Último erro: Salvar: disco cheio')))
assert(find((a, n) => n.type === 'pre' && n.text?.includes('[save_score] disco cheio')))
assert(byText('Abrir no e-mail'))
saveError = undefined
app.unmount()
// A criação a partir da tela inicial usa projeções reais, não a partitura de
// exemplo devolvida pelo mock genérico. O comando PDF usa o mesmo registro.
const genericInvoke = window.__TAURI_INTERNALS__.invoke
let createdPage = emptyScore
let createdSource = freshSources[0]
let createdFile
let createdDirty = false
let creationState = 0
let cancelExport = true
const creationOperations = []
const exportRequests = []
const creationView = () => ({pages:[createdPage], revision:creationState, dirty:createdDirty, canUndo:createdDirty})
window.__TAURI_INTERNALS__.invoke = async (command, args) => {
  switch (command) {
    case 'start_document':
      createdPage = emptyScore; createdSource = freshSources[0]; createdDirty = false; creationState = 0
      return creationView()
    case 'gabc_source': return [createdSource, false, positions.get(createdSource)]
    case 'apply_gabc':
      assert.equal(args.text, freshSources[1])
      assert.equal(creationState, 0)
      creationOperations.push(args)
      createdPage = startedScore; createdSource = freshSources[1]; creationState = 1; createdDirty = true
      return [creationView(), positions.get(createdSource)]
    case 'insert_note':
      assert.equal(creationState, 1)
      assert.equal(args.slot.group, 1)
      assert.equal(args.slot.anchor, 0)
      assert.equal(args.slot.after, true)
      assert.equal(args.slot.position, 'h')
      creationOperations.push(args)
      createdPage = addedScore; createdSource = freshSources[2]; creationState = 2; createdDirty = true
      return [creationView(), 1]
    case 'edit_note':
      assert.equal(creationState, 2)
      assert.equal(args.index, 0)
      assert.deepEqual(args.edit, {type:'shape',value:{shape:'virga'}})
      assert.equal(args.baseRevision, 2)
      creationOperations.push(args)
      const oldGroups = createdPage.groups
      createdPage = shapedScore; createdSource = freshSources[3]; creationState = 3; createdDirty = true
      const start = oldGroups.findIndex((g, i) => JSON.stringify(g) !== JSON.stringify(createdPage.groups[i]))
      assert(start >= 0)
      return {...creationView(), pages:[], patch:{baseRevision:2,piece:0,start,
        remove:oldGroups.length-start,groups:createdPage.groups.slice(start)}}
    case 'save_score':
      assert.equal(args.format, 'gabc')
      creationOperations.push(args)
      createdFile = createdSource; createdDirty = false
      writeFileSync(dir + '/criacao-salva.gabc', createdFile)
      return {name:'Criacao.gabc',count:1}
    case 'open_file':
      if (createdFile) {
        createdPage = shapedScore; createdSource = createdFile; createdDirty = false
        return {name:'Criacao.gabc',format:'gabc',view:creationView()}
      }
      // Um GABC legítimo com a mesma música do modelo não é uma peça nova.
      return {name:'Sem título.gabc',format:'gabc',view:{pages:[emptyScore],dirty:false,canUndo:false}}
    case 'export_score':
      assert.equal(args.extension,'pdf')
      assert(args.data.startsWith('JVBER'))
      exportRequests.push(args)
      if (cancelExport) return null
      writeFileSync(dir+'/criacao.pdf', Buffer.from(args.data,'base64'))
      return 'Criacao.pdf'
    case 'export_latex':
      exportRequests.push(args)
      assert.equal(args.piece,0)
      assert.match(args.latex,/\\gregorioscore/)
      writeFileSync(dir+'/criacao.tex',args.latex)
      return 'Criacao-gregorio'
    default: return genericInvoke(command, args)
  }
}
incomingFile = null
const creationRoot = node('root')
const creationApp = renderer.createApp(App)
creationApp.mount(creationRoot)
const creationFind = (predicate) => find(predicate, creationRoot)
const newCreation = () => creationFind(a => a.class === 'card primary')
const starterField = () => creationFind(a => a.id === 'starter')
const createForm = () => creationFind(a => a.class === 'starter')
const creationTab = async id => {
  creationFind(a => a['data-toolbar-tab'] === id).attrs.onClick()
  await tick()
}
const creationAction = id => creationFind((a,n) => n.type === 'button' && a['data-action-id'] === id)
const runCreationAction = async id => {
  assert(!creationAction(id).attrs.disabled,id)
  creationAction(id).attrs.onClick()
  await tick(); await tick()
}
await tick()
assert(newCreation())
newCreation().attrs.onClick()
await tick()
creationFind(a => a['data-start'] === 'blank').attrs.onClick()
await tick(); await tick()
assert(starterField())
assert.equal(creationFind(a=>a.class==='starter').children.some(n=>n.type==='button' && n.attrs.disabled),true)
// Cancelar a troca mantém o texto inicial que ainda não foi enviado ao Rust.
starterField().attrs['onUpdate:modelValue']('Ky-ri-e')
await tick()
answer = 'cancel'
await runCreationAction('file.open')
assert(starterField())
assert(!createForm().children.find(n=>n.type==='button').attrs.disabled)
assert.equal(creationState,0)
answer = 'discard'
await createForm().attrs.onSubmit({preventDefault(){}})
await tick()
assert(!starterField())
assert.equal(creationState,1)
assert.equal(descend(creationRoot,n=>n.attrs['data-note']!==undefined).length,3)
const creationSheet = () => creationFind(a=>a.class?.split(' ').includes('sheet'))
const creationPoint = index => {
  const glyph=creationFind(a=>a['data-note']===index).parent
  const coords=n=>n.attrs.transform.match(/-?[\d.]+/g).map(Number)
  const [x,y]=coords(glyph),[left,,stretch]=coords(glyph.parent),[,top]=coords(glyph.parent.parent)
  return {clientX:93+scale*(left+x*stretch),clientY:-44+scale*(top+y)}
}
const creationFire=(type,p,extras={})=>creationSheet().attrs['on'+type]({
  target:creationSheet(),pointerId:11,button:0,isPrimary:true,preventDefault(){},stopPropagation(){},...p,...extras
})
await runCreationAction('notation.insert')
const nextNote = creationPoint(0)
nextNote.clientX += 22*scale
nextNote.clientY -= 50*scale
creationFire('Pointermove',nextNote)
await tick()
assert(creationFind(a=>a.class==='preview'))
creationFire('ClickCapture',nextNote)
await tick()
assert.equal(creationState,2)
creationFind(a=>a.title?.startsWith('Voltar a selecionar')).attrs.onClick()
await tick()
creationFire('Pointerdown',creationPoint(0))
creationFire('Pointerup',creationPoint(0))
await tick()
await creationTab('notation')
await runCreationAction('notation.shape')
creationFind(a=>/^Mudar .* para Virga/.test(a.title??'')).attrs.onClick({shiftKey:false})
await tick()
assert.equal(creationState,3)
assert.equal(descend(creationRoot,n=>n.attrs['data-note']!==undefined).length,4)
await creationTab('home')
const previousSaveStorage=globalThis.localStorage
globalThis.localStorage={
  getItem:key=>key==='notker.preferences'?JSON.stringify({interfaceProfile:'beginner',scoreFolder:'/tmp/Partituras'}):previousSaveStorage.getItem(key),
  setItem:(...args)=>previousSaveStorage.setItem(...args),
}
await runCreationAction('file.save')
assert.equal(creationOperations.at(-1).folder,'/tmp/Partituras')
globalThis.localStorage=previousSaveStorage
assert.equal(createdFile,freshSources[3])
// Exportação pelo comando da faixa: o renderizador Vue simulado entrega ao
// gerador real de PDF a árvore SVG produzida por PrintPage. Só o diálogo é mock.
await runCreationAction('file.print')
assert(creationFind(a=>a.class?.split(' ').includes('print-preview')))
const svgTags=new Set(['svg','g','text','tspan','line','path','circle','rect','defs','style','title','polygon','polyline'])
function domSvg(n) {
  if(n.domKind===3) return {nodeType:3,textContent:n.text??n.type}
  if(n.domKind!==1 || !svgTags.has(n.type)) return {nodeType:8}
  const attributes=Object.entries(n.attrs).filter(([k,v])=>typeof v==='string'||typeof v==='number').map(([name,value])=>({name,value:String(value)}))
  const childNodes=[...(n.text?[{nodeType:3,textContent:n.text}]:[]),...n.children.map(domSvg)]
  return {nodeType:1,localName:n.type,attributes,childNodes}
}
const stack=creationFind(a=>a.class?.split(' ').includes('paper-stack'))
stack.querySelectorAll=selector=>{
  assert.equal(selector,'svg.paper')
  return descend(stack,n=>n.type==='svg'&&n.attrs.class?.split(' ').includes('paper')).map(domSvg)
}
globalThis.FileReader=class {
  async readAsDataURL(blob) {
    this.result='data:'+blob.type+';base64,'+Buffer.from(await blob.arrayBuffer()).toString('base64')
    this.onload()
  }
}
const pdfButton=()=>creationFind((a,n)=>n.type==='button'&&hasLabel(n,'Exportar PDF…'))
const waitExport=async n=>{
  for(let i=0;i<100&&exportRequests.length<n;i++) {
    await new Promise(resolve=>setTimeout(resolve,10));await tick()
  }
  assert.equal(exportRequests.length,n, dump(creationRoot).slice(-1200))
  await tick()
}
const previousExportStorage = globalThis.localStorage
let exportPrefs={interfaceProfile:'beginner',displayName:'Nome local',embedSource:true}
globalThis.localStorage = {
  getItem: key => key === 'notker.preferences'
    ? JSON.stringify(exportPrefs)
    : previousExportStorage?.getItem(key) ?? null,
  setItem: (key, value) => previousExportStorage?.setItem(key, value),
}
pdfButton().attrs.onClick()
await waitExport(1)
assert(!creationFind((a,n)=>a.role==='status'&&n.text?.includes('PDF salvo')))
cancelExport=false
pdfButton().attrs.onClick()
await waitExport(2)
assert(creationFind((a,n)=>a.role==='status'&&n.text?.includes('Criacao.pdf')))
assert.equal(exportRequests[1].origin.pieces[0].index,0)
assert.deepEqual(exportRequests[0],exportRequests[1])
assert.equal(exportRequests[1].origin.embedSource,true)
assert.equal(exportRequests[1].origin.author,'')
assert(!Object.hasOwn(exportRequests[1].origin,'displayName'))
exportPrefs={...exportPrefs,author:'Editor Teste',includeAuthor:true,embedSource:false}
pdfButton().attrs.onClick()
await waitExport(3)
assert.equal(exportRequests[2].origin.author,'Editor Teste')
assert.equal(exportRequests[2].origin.embedSource,false)
exportPrefs={...exportPrefs,includeAuthor:false}
pdfButton().attrs.onClick()
await waitExport(4)
assert.equal(exportRequests[3].origin.author,'')
assert.equal(exportRequests[3].origin.embedSource,false)
globalThis.localStorage = previousExportStorage
creationFind(a=>a.title?.startsWith('Voltar ao editor')).attrs.onClick()
await tick()
assert(!creationFind(a=>a.class?.split(' ').includes('print-preview')))
await creationTab('project')
await runCreationAction('file.latex')
assert.equal(exportRequests.length,5)
await creationTab('home')
await runCreationAction('file.open')
assert(!starterField())
assert.equal(descend(creationRoot,n=>n.attrs['data-note']!==undefined).length,4)
// Nova peça sem salvar: "A(g)" aberto do disco não deve reativar o formulário.
createdFile=undefined
await runCreationAction('file.open')
assert(!starterField())
// Exportar antes de clicar Criar sílabas valida e aplica o rascunho,
// nunca a letra provisória A, nem um texto inválido.
await runCreationAction('file.new')
assert(!starterField())
creationFind(a => a['data-start'] === 'blank').attrs.onClick()
await tick(); await tick()
assert(starterField())
starterField().attrs['onUpdate:modelValue']('Ky--ri')
await tick()
await runCreationAction('file.print')
assert(!creationFind(a=>a.class?.split(' ').includes('print-preview')))
assert.equal(creationState,0)
assert(creationFind(a=>a.role==='alert'))
starterField().attrs['onUpdate:modelValue']('Ky-ri-e')
await tick()
await runCreationAction('file.print')
assert.equal(creationState,1)
assert(creationFind(a=>a.class?.split(' ').includes('print-preview')))
creationFind(a=>a.title?.startsWith('Voltar ao editor')).attrs.onClick()
await tick()
assert(!starterField())
creationApp.unmount()
delete globalThis.FileReader
window.__TAURI_INTERNALS__.invoke=genericInvoke
// Sem arquivo, a tela inicial vem antes do editor e só libera o que faz sentido nela.
incomingFile = null
const welcomeRoot = node('root')
const fresh = renderer.createApp(App)
fresh.mount(welcomeRoot)
await tick()
const newCard = () => find((a, n) => a.class === 'card primary', welcomeRoot)
const sheetShown = () => !!find((a) => a.class?.split(' ').includes('sheet'), welcomeRoot)
assert(newCard() && !sheetShown())
// O seletor de referência é só para mídias. Cancelar mantém a tela inicial.
const previousPicker = window.__TAURI_INTERNALS__.invoke
let referenceOptions
window.__TAURI_INTERNALS__.invoke = async (command, args) => {
  if (command === 'open_file') {
    referenceOptions = args
    return null
  }
  return previousPicker(command, args)
}
newCard().attrs.onClick()
await tick()
const chooser = find(a => a['aria-labelledby'] === 'creation-title', welcomeRoot)
find((a,n) => n.type === 'button' && dump(n).includes('PDF'), chooser).attrs.onClick()
await tick(); await tick()
assert.equal(referenceOptions?.referenceOnly, true)
assert(newCard() && !sheetShown())
window.__TAURI_INTERNALS__.invoke = previousPicker
const sent = commands.length
window.dispatchEvent(Object.assign(new Event('keydown'), { key: 's', ctrlKey: true }))
window.dispatchEvent(Object.assign(new Event('keydown'), { key: 'Insert' }))
await tick()
assert.equal(commands.length, sent)
newCard().attrs.onClick()
await tick()
assert(newCard() && !sheetShown())
assert(find(a => a['aria-labelledby'] === 'creation-title', welcomeRoot))
find(a => a['data-start'] === 'blank', welcomeRoot).attrs.onClick()
await tick()
await tick()
assert(!newCard() && sheetShown())
// O logo volta à tela inicial, e dali se abre outra peça.
const home = () => find((a) => a['aria-label'] === 'Tela inicial', welcomeRoot)
assert(!home().attrs.disabled)
await home().attrs.onClick()
await tick()
assert(newCard() && !sheetShown() && home().attrs.disabled)
newCard().attrs.onClick()
await tick()
assert(newCard() && !sheetShown())
assert(find(a => a['aria-labelledby'] === 'creation-title', welcomeRoot))
find(a => a['data-start'] === 'blank', welcomeRoot).attrs.onClick()
await tick()
await tick()
assert(!newCard() && sheetShown())
// A tela inicial cria projeto pela mesma ação do menu.
await home().attrs.onClick()
await tick()
const projectCard = find((a, n) => n.type === 'button' && a.class === 'card' && dump(n).includes('Novo projeto'), welcomeRoot)
assert(projectCard)
projectCard.attrs.onClick()
await tick()
await tick()
assert.equal(projectConversions, 1)
assert(sheetShown())
// Abrir um projeto de duas peças e imprimir todas pela faixa.
openedProject = true
find((a, n) => n.type === 'button' && a['data-action-id'] === 'file.open', welcomeRoot).attrs.onClick()
await tick()
await tick()
openedProject = false
// O editor é o ponto de entrada da composição persistente. O clique
// escolhe uma fronteira real de sistema, sem alterar a notação.
find(a => a['data-toolbar-tab'] === 'home', welcomeRoot).attrs.onClick()
await tick()
const editorAction = id=>find((a,n)=>n.type==='button'&&a['data-action-id']===id,welcomeRoot)
const editorSheet=()=>find(a=>a.class?.split(' ').includes('sheet'),welcomeRoot)
const clickEditorial=(attribute,target)=>{
  assert(target)
  editorSheet().attrs.onClickCapture({target:{closest:selector=>selector==='['+attribute+']'?target:null},stopPropagation(){}})
}
assert(!editorAction('booklet.text').attrs.disabled)
editorAction('booklet.text').attrs.onClick()
await tick()
const editorialGap=find(a=>Object.hasOwn(a,'data-booklet-insert'),welcomeRoot)
assert(editorialGap,'intervalo destacado entre pautas')
clickEditorial('data-booklet-insert',editorialGap)
await tick()
find(a=>Object.hasOwn(a,'data-booklet-editor-text'),welcomeRoot).attrs['onUpdate:modelValue']('Rubrica do livreto')
await tick()
await find(a=>Object.hasOwn(a,'data-booklet-editor-add'),welcomeRoot).attrs.onClick()
await tick();await tick()
assert(savedBookletEntries[0].some(b=>b.text==='Rubrica do livreto'))
assert(find(a=>Object.hasOwn(a,'data-booklet-block'),editorSheet()))
// O mesmo alvo aceita uma imagem, normalizada pelo caminho de importação
// compartilhado. A imagem e o texto permanecem blocos independentes.
editorAction('booklet.image').attrs.onClick()
await tick()
clickEditorial('data-booklet-insert',find(a=>Object.hasOwn(a,'data-booklet-insert'),welcomeRoot))
await tick()
const createForBooklet=document.createElement
const oldImage=globalThis.Image
globalThis.Image=class {naturalWidth=40;naturalHeight=20;async decode(){}}
document.createElement=tag=>tag==='canvas'?{
  getContext:()=>({fillRect(){},drawImage(){}}),
  toDataURL:()=>'data:image/jpeg;base64,AA==',
}:createForBooklet(tag)
const imageFile=new Blob(['test'],{type:'image/jpeg'})
Object.defineProperty(imageFile,'name',{value:'teste.jpg'})
try{
  const imageInput=find(a=>Object.hasOwn(a,'data-booklet-editor-file'),welcomeRoot)
  imageInput.attrs.onChange({target:{files:[imageFile],value:'teste.jpg'}})
  await tick();await tick()
}finally{document.createElement=createForBooklet;globalThis.Image=oldImage}
assert(savedBookletEntries[0].some(b=>b.kind==='image'&&b.name==='teste.jpg'))
const imageBlock=savedBookletEntries[0].find(b=>b.kind==='image')
assert(find((a,n)=>n.type==='image'&&a.href===imageBlock.src,editorSheet()))
const widthInput=find(a=>Object.hasOwn(a,'data-booklet-editor-width'),welcomeRoot)
assert(widthInput)
widthInput.attrs['onUpdate:modelValue'](45)
await tick()
await find(a=>Object.hasOwn(a,'data-booklet-editor-update'),welcomeRoot).attrs.onClick()
await tick();await tick()
assert.equal(savedBookletEntries[0].find(b=>b.id===imageBlock.id).percentage,45)
// A impressão já recebe a composição sem operação de guardar adicional.
find(a => a['data-toolbar-tab'] === 'project', welcomeRoot).attrs.onClick()
await tick()
const printProject=editorAction('project.printAll')
assert(!printProject.attrs.disabled)
printProject.attrs.onClick()
await tick()
const printOptions=find(a=>a.class?.split(' ').includes('print-options'),welcomeRoot)
assert.equal(printOptions.children.filter(n=>n.attrs.class==='entry').length,2)
assert(dump(welcomeRoot).includes('Rubrica do livreto'))
assert(find((a,n)=>n.type==='image'&&a.href===imageBlock.src,welcomeRoot))
assert(!find(a=>Object.hasOwn(a,'data-booklet-save'),printOptions))
find(a=>a.title==='Voltar ao editor (Esc)',welcomeRoot).attrs.onClick()
await tick()
clickEditorial('data-booklet-block',find(a=>a['data-booklet-block']===imageBlock.id,editorSheet()))
await tick()
assert(find(a=>Object.hasOwn(a,'data-booklet-editor-width'),welcomeRoot))
await find(a=>Object.hasOwn(a,'data-booklet-editor-remove'),welcomeRoot).attrs.onClick()
await tick();await tick()
assert(!savedBookletEntries[0].some(b=>b.id===imageBlock.id))
assert(savedBookletEntries[0].some(b=>b.text==='Rubrica do livreto'))
console.log('Livreto: ferramentas do editor, inclusão de texto e imagem, seleção, largura, remoção e prévia persistente verificadas.')
fresh.unmount()
// O editor só troca de documento ao concluir a leitura. O código incorporado dispensa o OMR.
globalThis.FileReader = class {
  readAsDataURL() {
    this.result = 'data:image/png;base64,AA=='
    this.onload()
  }
}
const originalInvoke = window.__TAURI_INTERNALS__.invoke
const media = { name: 'livro.png', mime: 'image/png', embedded: null }
let finishReading
const readings = []
const transcriptions = []
window.__TAURI_INTERNALS__.invoke = async (command, args) => {
  if (command === 'open_file' && args.mediaOnly) return media
  if (command === 'take_reference') return new ArrayBuffer(1)
  if (command === 'recognize_page') {
    readings.push(args)
    return new Promise((resolve) => (finishReading = resolve))
  }
  if (command === 'open_transcription') {
    transcriptions.push(args.pages)
    return view(study)
  }
  return originalInvoke(command, args)
}
const mediaRoot = node('root')
const reader = renderer.createApp(App)
reader.mount(mediaRoot)
await tick()
const mediaButton = (text) =>
  find((a, n) => n.type === 'button' && dump(n).includes(text), mediaRoot)
const readCard = () => mediaButton('Copiar de um PDF ou imagem')
const review = () => find((a) => a.class === 'review', mediaRoot)
const scan = { gabc: '%%\n(c4) A(g)', warnings: ['Conferir a clave'], overlay: '<svg/>' }
readCard().attrs.onClick()
await tick()
assert(find((a) => a['aria-labelledby'] === 'omr-title', mediaRoot))
mediaButton('Cancelar').attrs.onClick()
finishReading(scan)
await tick()
assert(readCard() && !review())
assert.equal(transcriptions.length, 0)
readCard().attrs.onClick()
await tick()
finishReading(scan)
await tick()
assert.deepEqual(transcriptions, [[scan.gabc]])
assert.match(dump(review()), /OMR · Beta.*Conferir a clave/)
const prediction = () => find((a) => a.class === 'prediction', mediaRoot)
const toggleOmr = find((a) => a.type === 'checkbox', review())
assert(!prediction())
toggleOmr.attrs['onUpdate:modelValue'](true)
await tick()
assert.equal(decodeURIComponent(prediction().attrs.src.split(',')[1]), scan.overlay)
toggleOmr.attrs['onUpdate:modelValue'](false)
await tick()
assert(!prediction())
await find((a) => a['aria-label'] === 'Tela inicial', mediaRoot).attrs.onClick()
await tick()
media.embedded = { name: 'livro.gabc', format: 'gabc', view: view(original) }
readCard().attrs.onClick()
await tick()
assert(!review() && find((a) => a.alt === media.name, mediaRoot))
assert.equal(readings.length, 2)
reader.unmount()
window.__TAURI_INTERNALS__.invoke = originalInvoke
// Descartar a cópia de recuperação pede um segundo clique.
let kept = JSON.stringify({ format: 'gabc', name: 'a.gabc', text: 'x', piece: 0, draft: null, time: 1 })
globalThis.localStorage = {
  getItem: (name) => (name === 'notker.recovery.v1' ? kept : null),
  setItem() {},
  removeItem: (name) => name === 'notker.recovery.v1' && (kept = null),
}
const recoveryRoot = node('root')
const crashed = renderer.createApp(App)
crashed.mount(recoveryRoot)
await tick()
const choice = (text) =>
  find((a, n) => n.type === 'button' && dump(n).includes(text), recoveryRoot)
choice('Descartar cópia').attrs.onClick()
await tick()
assert(kept && !choice('Recuperar'))
choice('Voltar').attrs.onClick()
await tick()
assert(choice('Recuperar'))
choice('Descartar cópia').attrs.onClick()
await tick()
choice('Descartar de vez').attrs.onClick()
await tick()
assert.equal(kept, null)
assert(!choice('Descartar'))
crashed.unmount()
// Primeiro uso: as escolhas permanecem em rascunho até concluir, então
// a mesma instalação não pergunta de novo. A configuração não abre
// o exemplo nem substitui a partitura recebida.
const initialStore = new Map()
globalThis.localStorage = {
  getItem: key => initialStore.get(key) ?? null,
  setItem: (key, value) => initialStore.set(key, value),
  removeItem: key => initialStore.delete(key),
}
document.documentElement = { dataset: {} }
incomingFile = null
const setupRoot = node('root')
const setupApp = renderer.createApp(App)
setupApp.mount(setupRoot)
await tick(); await tick()
const setup = () => find(a => a['aria-labelledby'] === 'first-run-title', setupRoot)
assert(setup())
assert.equal(find(a => a.class === 'app-head', setupRoot).attrs.inert, true)
const selectOption = (value, option) => {
  const field = find((a,n) => n.type === 'select' && n.children.some(c => c.attrs.value === value), setup())
  assert(field, value)
  if (field.attrs['onUpdate:modelValue']) field.attrs['onUpdate:modelValue'](option)
  else field.attrs.onChange({ target: { value: option } })
}
selectOption('pt-BR', 'en')
await tick()
assert(dump(setup()).includes('Welcome to Notker'))
selectOption('pt-BR', 'it')
await tick()
assert(dump(setup()).includes('Benvenuto in Notker'))
selectOption('pt-BR', 'pt-BR')
await tick()
find(a=>a.name==='display-name',setup()).attrs.onChange({target:{value:'  Cantor  '}})
await tick()
selectOption('beginner', 'advanced')
await tick()
selectOption('blank', 'blank')
await tick()
selectOption('score', 'split')
await tick()
find(a=>a.name==='audition',setup()).attrs.onChange({target:{checked:false}})
await tick()
find(a=>a.name==='author',setup()).attrs.onChange({target:{value:' Editor Teste '}})
await tick()
find(a=>a.name==='include-author',setup()).attrs.onChange({target:{checked:true}})
await tick()
assert(dump(setup()).includes('/tmp/Documentos/Notker'))
find(a=>a['data-choose-score-folder']!==undefined,setup()).attrs.onClick()
await tick(); await tick()
assert(dump(setup()).includes('/tmp/Partituras'))
folderChoice=null
find(a=>a['data-choose-score-folder']!==undefined,setup()).attrs.onClick()
await tick(); await tick()
assert(dump(setup()).includes('/tmp/Partituras'))
find(a=>a['data-reset-score-folder']!==undefined,setup()).attrs.onClick()
await tick()
assert(dump(setup()).includes('/tmp/Documentos/Notker'))
folderChoice='/tmp/Partituras'
find(a=>a['data-choose-score-folder']!==undefined,setup()).attrs.onClick()
await tick(); await tick()
find((a,n) => n.type === 'button' && dump(n).includes('Vigília'), setup()).attrs.onClick()
await tick()
assert.equal(document.documentElement.dataset.theme, 'dark')
assert.equal(find(a=>a['data-embed-source']==='true',setup()).attrs['aria-pressed'],false)
assert.equal(initialStore.has('notker.preferences'), false)
find((a,n) => n.type === 'button' && dump(n).includes('Começar a usar'), setup()).attrs.onClick()
await tick(); await tick()
assert(!setup())
assert(!find(a => a.class === 'card primary', setupRoot))
const initialPrefs = JSON.parse(initialStore.get('notker.preferences'))
assert.equal(initialPrefs.interfaceProfile, 'advanced')
assert.equal(initialPrefs.start, 'blank')
assert.equal(initialPrefs.view, 'split')
assert.equal(initialPrefs.audition, false)
assert.equal(initialPrefs.displayName, 'Cantor')
assert.equal(initialPrefs.embedSource, false)
assert.equal(initialPrefs.author, 'Editor Teste')
assert.equal(initialPrefs.includeAuthor,true)
assert.equal(initialPrefs.scoreFolder,'/tmp/Partituras')
assert.equal(initialStore.get('notker.theme'), 'dark')
setupApp.unmount()
const againRoot = node('root')
const againApp = renderer.createApp(App)
againApp.mount(againRoot)
await tick(); await tick()
assert(!find(a => a['aria-labelledby'] === 'first-run-title', againRoot))
assert(!find(a => a.class === 'card primary', againRoot))
assert.deepEqual(JSON.parse(initialStore.get('notker.preferences')), initialPrefs)
againApp.unmount()
// Os padrões também são confirmados explicitamente, sem precisar alterar nenhum campo.
initialStore.clear()
const recentFixture = [
  { path: '/tmp/livro/arquivo-com-nome-muito-longo-para-a-linha.pdf', name: 'arquivo-com-nome-muito-longo-para-a-linha.pdf', folder: 'livro' },
  { path: '/tmp/outra/peca.gabc', name: 'peca.gabc', folder: 'outra' },
  { path: '/tmp/peca.png', name: 'peca.png', folder: 'tmp' },
]
let recentOpened
const previousRecentInvoke = window.__TAURI_INTERNALS__.invoke
window.__TAURI_INTERNALS__.invoke = async (command,args) => {
  if (command==='recent_files') return recentFixture
  if (command==='open_recent') {
    recentOpened = args.path
    return { name: 'peca.gabc', format: 'gabc', view: view(lab) }
  }
  return previousRecentInvoke(command,args)
}
const defaultsRoot = node('root')
const defaultsApp = renderer.createApp(App)
defaultsApp.mount(defaultsRoot)
await tick(); await tick()
const defaultsDialog = find(a => a['aria-labelledby'] === 'first-run-title', defaultsRoot)
assert(defaultsDialog)
find((a,n) => n.type === 'button' && dump(n).includes('Começar a usar'), defaultsDialog).attrs.onClick()
await tick()
assert(initialStore.has('notker.preferences'))
assert.equal(JSON.parse(initialStore.get('notker.preferences')).embedSource,false)
assert(find(a => a.class === 'card primary', defaultsRoot))
const recentRows = descend(defaultsRoot,n=>n.attrs.class==='recent-file')
assert.equal(recentRows.length,3)
for (const [i,row] of recentRows.entries()) {
  assert.equal(row.attrs['data-action-id'],'recent:'+recentFixture[i].path)
  assert.equal(row.attrs.title,recentFixture[i].path)
  assert.equal(row.children.filter(n=>n.domKind===1).length,3)
  assert(dump(row).includes(recentFixture[i].name))
  assert(dump(row).includes(recentFixture[i].folder))
}
assert(!find(a=>a.class==='sc-list__row',find(a=>a.class==='recent-list',defaultsRoot)))
const openSettingsFromWelcome = find((a,n) => n.type === 'button' && a['data-action-id'] === 'settings.general' && n.parent?.attrs.class === 'welcome-head', defaultsRoot)
assert(openSettingsFromWelcome)
openSettingsFromWelcome.attrs.onClick()
await tick()
const generalSettings = find(a => a['aria-labelledby'] === 'settings-title', defaultsRoot)
assert(generalSettings && find((a,n) => n.type === 'select' && n.children.some(c => c.attrs.value === 'beginner'), generalSettings))
assert(!find(a=>a['data-embed-source']==='true',generalSettings))
const autoPreference = find(a=>a.name==='auto-save',generalSettings)
assert.equal(autoPreference.attrs.checked,false)
autoPreference.attrs.onChange({target:{checked:true}})
await tick()
assert.equal(JSON.parse(initialStore.get('notker.preferences')).autoSave,true)
autoPreference.attrs.onChange({target:{checked:false}})
await tick()
assert.equal(JSON.parse(initialStore.get('notker.preferences')).autoSave,false)
const updatePreference = find(a=>a.name==='check-updates',generalSettings)
assert.equal(updatePreference.attrs.checked,true)
updatePreference.attrs.onChange({target:{checked:false}})
await tick()
assert.equal(JSON.parse(initialStore.get('notker.preferences')).checkUpdates,false)
updatePreference.attrs.onChange({target:{checked:true}})
await tick()
assert.equal(JSON.parse(initialStore.get('notker.preferences')).checkUpdates,true)
find(a=>a.name==='display-name',generalSettings).attrs.onChange({target:{value:'  Cecilia  '}})
await tick()
const settingSection = async id => {
  find(a=>a['data-settings-section']===id,generalSettings).attrs.onClick()
  await tick()
  assert.equal(find(a=>a['data-settings-section']===id,generalSettings).attrs['aria-current'],'page')
}
for (const id of ['editing','styles','shortcuts']) await settingSection(id)
const captureField = id => find(a=>a['data-shortcut-id']===id,generalSettings)
assert.equal(captureField('view.hand').attrs.value,'H')
const bind = (id,key) => captureField(id).attrs.onKeydown({key,preventDefault(){},stopPropagation(){}})
bind('help.about','F8')
await tick()
assert.equal(captureField('help.about').attrs.value,'F8')
assert.equal(JSON.parse(initialStore.get('notker.shortcuts'))['help.about'],'F8')
assert(captureField('tool.punctum') && captureField('file.git') && captureField('code.format'))
assert(!captureField('play.rhythm'))
assert(!captureField('play.chords'))
for (const id of ['memory','export']) await settingSection(id)
assert(!find(a=>a.name==='display-name',generalSettings))
assert.equal(find(a=>a['data-embed-source']==='true',generalSettings).attrs['aria-pressed'],false)
find(a=>a['data-embed-source']==='true',generalSettings).attrs.onClick()
await tick()
assert.equal(JSON.parse(initialStore.get('notker.preferences')).embedSource,true)
find(a=>a['data-embed-source']==='false',generalSettings).attrs.onClick()
await tick()
assert.equal(JSON.parse(initialStore.get('notker.preferences')).embedSource,false)
assert.equal(JSON.parse(initialStore.get('notker.preferences')).author,'')
find((a,n)=>n.type==='button'&&hasLabel(n,'Fechar'),generalSettings).attrs.onClick()
await tick()
assert(dump(defaultsRoot).includes('Olá, Cecilia!'))
await key('F8')
const remappedAbout = find(a=>a['aria-label']==='Sobre o Notker'&&a.role==='dialog',defaultsRoot)
assert(remappedAbout,'atalho novo executa ação antes sem atalho')
find((a,n)=>n.type==='button'&&hasLabel(n,'Fechar'),remappedAbout).attrs.onClick()
await tick()
recentRows[1].attrs.onClick()
await tick(); await tick()
assert.equal(recentOpened,recentFixture[1].path)
assert(!find(a=>a.class==='recent-list',defaultsRoot))
defaultsApp.unmount()
window.__TAURI_INTERNALS__.invoke = previousRecentInvoke
// Um arquivo recebido na primeira abertura permanece aberto após a configuração.
initialStore.clear()
incomingFile = { name: 'arquivo-recebido.gabc', format: 'gabc', view: view(lab) }
const incomingRoot = node('root')
const incomingApp = renderer.createApp(App)
incomingApp.mount(incomingRoot)
await tick(); await tick()
const incomingDialog = find(a => a['aria-labelledby'] === 'first-run-title', incomingRoot)
assert(incomingDialog)
find((a,n) => n.type === 'button' && dump(n).includes('Começar a usar'), incomingDialog).attrs.onClick()
await tick()
assert(!find(a => a.class === 'card primary', incomingRoot))
assert(dump(incomingRoot).includes('arquivo-recebido.gabc'))
incomingApp.unmount()
incomingFile = null
console.log('Primeiro uso, nome local, exportação editável, navegação das configurações e arquivos recentes verificados.')

// Testadores recebem o aviso em segundo plano, sem bloquear a partitura.
// A rede e a abertura do navegador são simuladas; a interface montada é a real.
initialStore.clear()
initialStore.set('notker.preferences', JSON.stringify({ interfaceProfile: 'beginner', checkUpdates: true }))
incomingFile = { name: 'em-edicao.gabc', format: 'gabc', view: view(lab) }
const beforeUpdateInvoke = window.__TAURI_INTERNALS__.invoke
const updateLinks = []
let updateChecks = 0
let finishUpdateCheck
let updateResponse = { currentVersion: '0.3.1', available: { version: '1.0.0', notes: 'Novas ferramentas', downloads: ['windowsInstaller', 'windowsPortable'] } }
let delayUpdateCheck = true
let updateOffline = false
let openUpdateError = false
// Simula a passagem das duas horas, preservando todos os demais timers do app.
const updateTimers = []
const updateTimeout = globalThis.setTimeout
globalThis.setTimeout = (callback, ms, ...args) => {
  if (ms === 2*60*60*1000) updateTimers.push(callback)
  return updateTimeout(callback, ms, ...args)
}
window.__TAURI_INTERNALS__.invoke = async (command, args) => {
  if (command === 'check_updates') {
    updateChecks++
    if (delayUpdateCheck) await new Promise(resolve => { finishUpdateCheck = resolve })
    if (updateOffline) throw 'release-unavailable'
    return updateResponse
  }
  if (command === 'open_update_link') {
    updateLinks.push(args)
    if (openUpdateError) throw 'cannot-open-release'
    return
  }
  return beforeUpdateInvoke(command, args)
}
const updateRoot = node('root')
const updateApp = renderer.createApp(App)
updateApp.mount(updateRoot)
await tick(); await tick()
const updateDialog = () => find(a => a['aria-labelledby'] === 'updates-title', updateRoot)
const updateBanner = () => find(a => Object.hasOwn(a, 'data-update-banner'), updateRoot)
assert.equal(updateChecks,1)
assert(dump(updateRoot).includes('em-edicao.gabc'))
assert(!updateDialog() && !updateBanner())
assert.equal(find(a=>a.class==='app-head',updateRoot).attrs.inert,false)
finishUpdateCheck()
await tick()
assert(updateBanner() && !updateDialog())
assert(dump(updateBanner()).includes('Notker 1.0.0'))
assert.equal(find(a=>a.class==='app-head',updateRoot).attrs.inert,false)
const countBeforeUpdate = commands.length
find(a=>a['data-action-id']==='help.updates',updateBanner()).attrs.onClick()
await tick()
assert(updateDialog() && dump(updateDialog()).includes('Novas ferramentas'))
assert.equal(updateChecks,2)
const retryUpdate = () => find(a=>Object.hasOwn(a,'data-update-check'),updateDialog())
assert.equal(retryUpdate().attrs.disabled,true)
retryUpdate().attrs.onClick() // mesmo que o evento chegue, não deve duplicar a consulta
assert.equal(updateChecks,2)
finishUpdateCheck()
await tick()
assert.equal(retryUpdate().attrs.disabled,false)
assert(find(a=>a['data-update-package']==='windowsInstaller',updateDialog()))
find(a=>a['data-update-package']==='windowsPortable',updateDialog()).attrs.onClick()
await tick()
assert.deepEqual(updateLinks.at(-1),{ version:'1.0.0', package:'windowsPortable' })
openUpdateError = true
find(a=>Object.hasOwn(a,'data-update-release'),updateDialog()).attrs.onClick()
await tick()
assert(dump(updateDialog()).includes('Não foi possível abrir o download'))
assert.equal(commands.length,countBeforeUpdate)
find(a=>Object.hasOwn(a,'data-update-close'),updateDialog()).attrs.onClick()
await tick()
assert(!updateDialog() && updateBanner())
find(a=>Object.hasOwn(a,'data-update-dismiss'),updateBanner()).attrs.onClick()
await tick()
assert(!updateBanner())
// Uma nova versão publicada durante uma sessão reaparece mesmo após fechar o aviso anterior.
delayUpdateCheck = false
updateResponse = {currentVersion:'0.3.1', available:{version:'1.0.1',notes:'Pequena correção',downloads:[]}}
assert(updateTimers.length)
updateTimers.at(-1)()
await tick()
assert.equal(updateChecks,3)
assert(dump(updateBanner()).includes('Notker 1.0.1') && !updateDialog())
// A verificação manual continua disponível no menu, mesmo com o aviso oculto.
const openUpdateMenu = async (root) => {
  find((a,n)=>a['aria-haspopup']==='menu' && n.text==='Ajuda',root).attrs.onClick({detail:1})
  await tick()
  find((a,n)=>a.class==='sc-menu__item' && dump(n).includes('Verificar atualizações…'),root).attrs.onClick()
  await tick()
}
delayUpdateCheck = false
updateOffline = true
await openUpdateMenu(updateRoot)
assert(dump(updateDialog()).includes('Não foi possível verificar atualizações'))
assert(dump(updateDialog()).includes('Notker 1.0.1'))
updateOffline = false
updateResponse = {currentVersion:'0.3.1', available:{version:'1.1.0',notes:'Outra versão',downloads:[]}}
retryUpdate().attrs.onClick()
await tick()
assert(dump(updateDialog()).includes('Notker 1.1.0'))
assert(!find(a=>a['data-update-package'],updateDialog()))
assert(find(a=>Object.hasOwn(a,'data-update-release'),updateDialog()))
find(a=>Object.hasOwn(a,'data-update-close'),updateDialog()).attrs.onClick()
await tick()
assert(dump(updateBanner()).includes('Notker 1.1.0'))
assert(dump(updateRoot).includes('em-edicao.gabc'))
assert.equal(commands.length,countBeforeUpdate)
updateApp.unmount()
// Preferência desabilitada persiste; ainda é possível pedir uma consulta manual.
initialStore.set('notker.preferences', JSON.stringify({ interfaceProfile: 'beginner', checkUpdates: false }))
const beforeOptOut = updateChecks
const optOutRoot = node('root')
const optOutApp = renderer.createApp(App)
optOutApp.mount(optOutRoot)
await tick(); await tick()
assert.equal(updateChecks,beforeOptOut)
assert(!find(a=>Object.hasOwn(a,'data-update-banner'),optOutRoot))
updateResponse = {currentVersion:'0.3.1',available:null}
await openUpdateMenu(optOutRoot)
const optOutDialog = find(a=>a['aria-labelledby']==='updates-title',optOutRoot)
assert.equal(updateChecks,beforeOptOut+1)
assert(dump(optOutDialog).includes('Você já está usando a versão mais recente disponível.'))
optOutApp.unmount()
globalThis.setTimeout = updateTimeout
window.__TAURI_INTERNALS__.invoke = beforeUpdateInvoke
incomingFile = null
console.log('Atualizações: consulta em segundo plano, aviso, seleção de download, falhas, nova versão e opt-out verificados.')
// A sessão guarda o arquivo efetivamente aberto/salvo, não o primeiro dos recentes.
const sessionKey = 'notker.session.v1'
const sessionPath = '/tmp/colecao.notker'
const sessionPosition = {path: sessionPath, piece:1, selected:2, view:'score', zoom:125}
const sessionFixture = {name:'colecao.notker', format:'notker', path:sessionPath,
  view:{...view(original), pages:[original,lab], project:[['Missa',2]]}}
let sessionOpened = [], sessionWrites = [], missingSession = false
let sessionFile = sessionFixture
const beforeSessionInvoke = window.__TAURI_INTERNALS__.invoke
window.__TAURI_INTERNALS__.invoke = async (command,args) => {
  if (command==='open_recent') {
    sessionOpened.push(args)
    if (missingSession) throw 'Arquivo removido.'
    return sessionFile
  }
  if (command==='recent_files') return recentFixture
  if (command==='start_document') return {pages:[emptyScore], dirty:false, canUndo:false}
  if (command==='save_score') {
    sessionWrites.push(args)
    return {name:'salvo.notker',count:1,path:'/tmp/salvo.notker'}
  }
  return beforeSessionInvoke(command,args)
}
const mountSession = async ({start='restore', saved=sessionPosition, recoveryCopy, incoming=null}={}) => {
  initialStore.clear()
  initialStore.set('notker.preferences',JSON.stringify({interfaceProfile:'beginner',start,checkUpdates:false}))
  if (saved) initialStore.set(sessionKey,JSON.stringify(saved))
  if (recoveryCopy) initialStore.set('notker.recovery.v1',JSON.stringify(recoveryCopy))
  incomingFile = incoming
  const root = node('root'), app = renderer.createApp(App)
  app.mount(root)
  await tick(); await tick(); await tick()
  return {root,app}
}
const currentSession = () => JSON.parse(initialStore.get(sessionKey) ?? 'null')
let session = await mountSession()
assert.deepEqual(sessionOpened,[{path:sessionPath,restoreSession:true}])
assert(dump(session.root).includes('colecao.notker'))
assert.equal(find(a=>a.class?.split(' ').includes('selected'),session.root)?.attrs['data-note'],2)
assert(dump(session.root).includes('125%'))
assert.deepEqual(currentSession(),sessionPosition)
assert.equal(sessionWrites.length,0)
await find(a=>a['aria-label']==='Tela inicial',session.root).attrs.onClick()
await tick()
assert.equal(currentSession(),null)
session.app.unmount()
// A preferência não impõe a sessão a quem escolheu a tela inicial.
session = await mountSession({start:'welcome'})
assert.equal(sessionOpened.length,1)
assert(find(a=>a.class==='card primary',session.root))
session.app.unmount()
// Um arquivo aberto pelo sistema ganha precedência.
const explicit = {name:'recebido.gabc', format:'gabc',path:'/tmp/recebido.gabc',view:view(original)}
session = await mountSession({incoming:explicit})
assert.equal(sessionOpened.length,1)
assert(dump(session.root).includes('recebido.gabc'))
assert.equal(currentSession().path,explicit.path)
session.app.unmount()
// Um rascunho recuperável não pode ser suplantado pela sessão.
const sessionRecovery = {format:'gabc',name:'rascunho.gabc',text:'%%\n(c4) A(g)',piece:0,draft:null,time:1}
session = await mountSession({recoveryCopy:sessionRecovery})
assert.equal(sessionOpened.length,1)
assert(find(a=>a['aria-labelledby']==='recovery-title',session.root))
assert.deepEqual(JSON.parse(initialStore.get('notker.recovery.v1')),sessionRecovery)
session.app.unmount()
// Caminho removido: tela inicial, aviso e nenhuma nova tentativa em loop.
missingSession = true
session = await mountSession()
assert.equal(sessionOpened.length,2)
assert(find(a=>a.class==='card primary',session.root))
assert(dump(session.root).includes('Não foi possível retomar a última sessão.'))
assert.equal(currentSession(),null)
session.app.unmount()
missingSession = false
// A peça pode ter mudado fora do Notker: índices obsoletos voltam ao começo.
sessionFile = {...sessionFixture,view:{...view(original),project:[['Missa',1]]}}
session = await mountSession({saved:{...sessionPosition,piece:999,selected:999,anchor:999,view:'split'}})
assert.equal(currentSession().piece,0)
assert.equal(currentSession().selected,0)
assert.equal(currentSession().anchor,undefined)
assert.equal(currentSession().view,'split')
assert.equal(currentSession().zoom,125)
assert.equal(sessionWrites.length,0)
session.app.unmount()
// Metadados inválidos não chegam à ponte nativa.
session = await mountSession({saved:{...sessionPosition,zoom:-1}})
assert.equal(sessionOpened.length,3)
assert(find(a=>a.class==='card primary',session.root))
session.app.unmount()
// Também conserva a seleção em intervalo e acompanha o novo caminho após Salvar.
sessionFile = sessionFixture
session = await mountSession({saved:{...sessionPosition,anchor:0}})
assert.equal(currentSession().anchor,0)
assert.equal(currentSession().selected,2)
await key('s',{ctrlKey:true})
await tick()
assert.equal(sessionWrites.length,1)
assert.equal(currentSession().path,'/tmp/salvo.notker')
session.app.unmount()
// Uma peça importada (sem arquivo próprio) não entra na sessão.
session = await mountSession({incoming:{name:'importado.gabc',format:'gabc',view:view(original)}})
assert.equal(currentSession(),null)
session.app.unmount()
window.__TAURI_INTERNALS__.invoke = beforeSessionInvoke
incomingFile = null
console.log('Sessão: retomada da partitura, peça, seleção, vista e zoom; abertura explícita, recuperação, arquivo removido e estado inválido verificados.')
// Salvamento automático: a montagem real do editor, com relógio e disco simulados.
// Só os timers de salvamento/recuperação são adiantados; cancelar um timer o remove.
const autoTimeout = globalThis.setTimeout, autoClearTimeout = globalThis.clearTimeout
const autoTimers = new Map()
globalThis.setTimeout = (callback, ms, ...args) => {
  if (ms !== 5000 && ms !== 700) return autoTimeout(callback,ms,...args)
  const token = {}
  autoTimers.set(token,{ms,run:()=>callback(...args)})
  return token
}
globalThis.clearTimeout = token => {
  if (autoTimers.delete(token)) return
  return autoClearTimeout(token)
}
async function autoTick(ms=5000) {
  for (const [token,timer] of [...autoTimers]) {
    if (timer.ms!==ms || !autoTimers.delete(token)) continue
    timer.run()
  }
  await tick(); await tick()
}
const autoPath = '/tmp/auto.gabc'
const autoInvocations = []
let autoPage, autoWritten, autoFail, autoCancel, autoName
const autosaveView = () => ({pages:[autoPage], dirty:autoPage!==autoWritten, canUndo:true, canRedo:true})
const autoBeforeInvoke = window.__TAURI_INTERNALS__.invoke
window.__TAURI_INTERNALS__.invoke = async (command,args) => {
  if (command==='edit_note') {
    autoPage = autoPage===up ? down : up
    source = readFileSync(files[autoPage===up ? 1 : 2],'utf8')
    return autosaveView()
  }
  if (command==='history') {
    autoPage = args.redo ? up : original
    source = readFileSync(files[args.redo ? 1 : 0],'utf8')
    return autosaveView()
  }
  if (command==='apply_gabc') {
    if (args.text.endsWith('(')) throw 'grupo musical incompleto'
    source = args.text
    autoPage = up
    return [autosaveView(),positions.get(readFileSync(files[1],'utf8'))]
  }
  if (command==='recovery_text') return [source,'gabc']
  if (command==='save_score') {
    autoInvocations.push(args)
    if (args.automatic && autoFail) throw autoFail
    if (!args.automatic && autoCancel) return null
    autoWritten = autoPage
    return {name:autoName,count:1,path:autoPath}
  }
  return autoBeforeInvoke(command,args)
}
async function mountAuto({enabled=true,hasPath=true,initialView='score',initialPage=original}={}) {
  initialStore.clear()
  initialStore.set('notker.preferences',JSON.stringify({interfaceProfile:'beginner',autoSave:enabled,
    view:initialView,checkUpdates:false}))
  autoPage=autoWritten=initialPage
  autoFail=undefined;autoCancel=false;autoName='auto.gabc'
  source=readFileSync(files[initialPage===up?1:initialPage===down?2:0],'utf8')
  incomingFile={name:autoName,format:'gabc',...(hasPath&&{path:autoPath}),view:autosaveView()}
  document.activeElement=null
  const root=node('root'),app=renderer.createApp(App)
  app.mount(root)
  await tick();await tick()
  return {root,app}
}
const autoStatus=(root,state)=>find(a=>a['data-autosave-state']===state,root)
let automatic=await mountAuto()
await autoTick()
assert.equal(autoInvocations.length,0,'arquivo limpo não é regravado')
await key('ArrowUp')
await autoTick(700)
assert(initialStore.has('notker.recovery.v1'))
assert.equal(autoInvocations.length,0)
await autoTick()
assert.deepEqual(autoInvocations.at(-1),{name:'auto.gabc',format:'gabc',choose:false,automatic:true})
assert(autoStatus(automatic.root,'saved'))
assert(!initialStore.has('notker.recovery.v1'))
assert.equal(autoInvocations.length,1)
await autoTick()
assert.equal(autoInvocations.length,1,'não regrava revisão limpa')
await key('z',{ctrlKey:true})
assert(dump(automatic.root).includes('Editado'))
await key('y',{ctrlKey:true})
await autoTick()
assert.equal(autoInvocations.length,1,'refazer a revisão salva cancela o timer')
await key('z',{ctrlKey:true})
await autoTick()
assert.equal(autoInvocations.length,2,'desfazer continua sendo nova alteração salvável')
assert(autoStatus(automatic.root,'saved'))
// Conflito externo: pausa, mantém rascunho e não volta a tentar a cada edição.
autoFail='O arquivo foi alterado, movido ou apagado fora do Notker.'
await key('ArrowUp')
await autoTick()
assert.equal(autoInvocations.length,3)
assert(autoStatus(automatic.root,'paused'))
assert(dump(automatic.root).includes(autoFail))
await autoTick(700)
assert(initialStore.has('notker.recovery.v1'))
await key('ArrowUp')
await autoTick()
assert.equal(autoInvocations.length,3)
autoCancel=true
await key('s',{ctrlKey:true})
assert(autoStatus(automatic.root,'paused'))
await autoTick()
assert.equal(autoInvocations.length,4,'cancelar manualmente não reativa')
autoCancel=false;autoFail=undefined
await key('s',{ctrlKey:true})
assert.equal(autoInvocations.length,5)
assert(!autoStatus(automatic.root,'paused'))
await key('ArrowUp')
await autoTick()
assert.equal(autoInvocations.length,6)
assert(autoStatus(automatic.root,'saved'))
automatic.app.unmount()
// Um documento novo/importado exige primeiro salvamento explícito.
automatic=await mountAuto({hasPath:false})
await key('ArrowUp')
await autoTick()
assert.equal(autoInvocations.length,6)
await key('s',{ctrlKey:true})
assert.equal(autoInvocations.length,7)
assert(!autoInvocations.at(-1).automatic)
await key('ArrowUp')
await autoTick()
assert.equal(autoInvocations.length,8)
automatic.app.unmount()
// A preferência desativada nunca grava em segundo plano.
automatic=await mountAuto({enabled:false})
await key('ArrowUp')
await autoTick()
assert.equal(autoInvocations.length,8)
automatic.app.unmount()
// Um rascunho GABC inválido continua recuperável e não grava a revisão anterior.
automatic=await mountAuto({initialView:'split'})
const autoCodeField=()=>find((a,n)=>n.type==='textarea'&&a['aria-label']?.includes('GABC'),automatic.root)
const invalidAutoCode=source+'('
autoCodeField().attrs.onInput({target:{value:invalidAutoCode}})
await tick()
await autoTick()
assert.equal(autoInvocations.length,8)
await new Promise(resolve=>autoTimeout(resolve,500))
await tick()
await autoTick(700)
assert.equal(JSON.parse(initialStore.get('notker.recovery.v1')).draft,invalidAutoCode)
await autoTick()
assert.equal(autoInvocations.length,8)
autoCodeField().attrs.onInput({target:{value:readFileSync(files[1],'utf8')}})
await new Promise(resolve=>autoTimeout(resolve,500))
await tick()
await autoTick()
assert.equal(autoInvocations.length,9)
assert(autoStatus(automatic.root,'saved'))
automatic.app.unmount()
// Fechar/trocar o documento antes do prazo não deixa um timer escrever a peça errada.
automatic=await mountAuto()
await key('ArrowUp')
await find(a=>a['aria-label']==='Tela inicial',automatic.root).attrs.onClick()
await tick()
await autoTick()
assert.equal(autoInvocations.length,9)
automatic.app.unmount()
automatic=await mountAuto()
await key('ArrowUp')
automatic.app.unmount()
await autoTick()
assert.equal(autoInvocations.length,9)
// Reinício: abre o conteúdo já gravado, sem uma recuperação falsa ou nova gravação.
automatic=await mountAuto({initialPage:up})
await autoTick()
assert.equal(autoInvocations.length,9)
assert(!dump(automatic.root).includes('— Editado'))
assert(!find(a=>a['aria-labelledby']==='recovery-title',automatic.root))
automatic.app.unmount()
window.__TAURI_INTERNALS__.invoke=autoBeforeInvoke
globalThis.setTimeout=autoTimeout
globalThis.clearTimeout=autoClearTimeout
autoTimers.clear()
incomingFile=null
console.log('Salvamento automático: opt-in, arquivo existente, recuperação, histórico, cancelamento, conflito, GABC inválido e troca de documento verificados.')
// Marcações do maestro: mesmo painel e revisão nas vistas quadrada/moderna.
initialStore.clear()
initialStore.set('notker.preferences',JSON.stringify({interfaceProfile:'beginner',checkUpdates:false}))
const maestroCalls=[], maestroModernCalls=[]
let maestroMarks=[]
const maestroProjectView=()=>({...view(original),pages:[original],project:null,maestro:[maestroMarks]})
incomingFile={name:'ensaio.gabc',format:'gabc',view:maestroProjectView(),path:'/tmp/ensaio.gabc'}
const maestroInvoke=window.__TAURI_INTERNALS__.invoke
window.__TAURI_INTERNALS__.invoke=async(command,args)=>{
  if(command==='maestro_change'){
    maestroCalls.push(args.operation)
    const op=args.operation
    if(op.type==='add')maestroMarks=[...maestroMarks,...op.marks.map(draft=>({draft,active:true}))]
    if(op.type==='update')maestroMarks=maestroMarks.map((m,i)=>i===op.index?{draft:op.mark,active:true}:m)
    if(op.type==='remove')maestroMarks=maestroMarks.filter((_,i)=>i!==op.index)
    return {...maestroProjectView(),dirty:true,canUndo:true}
  }
  if(command==='modern_score'){maestroModernCalls.push(args);return ['<svg/>']}
  return maestroInvoke(command,args)
}
const maestroRoot=node('root'), maestroApp=renderer.createApp(App)
maestroApp.mount(maestroRoot)
await tick();await tick()
assert(find((a,n)=>n.type==='button'&&a['data-action-id']==='maestro.panel',maestroRoot))
find((a,n)=>n.type==='button'&&a['data-action-id']==='maestro.panel',maestroRoot).attrs.onClick()
await tick()
const maestroPanel=()=>find(a=>a['aria-label']==='Marcações do maestro'&&a.class?.includes('maestro-panel'),maestroRoot)
assert(maestroPanel())
const maestroButton=(label)=>find((a,n)=>n.type==='button'&&(a['aria-label']===label||dump(n).includes(label)),maestroPanel())
maestroButton('Circular seleção').attrs.onClick()
await tick()
assert.equal(maestroCalls[0].marks[0].shape.type,'circle')
assert.equal(descend(maestroRoot,n=>n.attrs['data-maestro-mark']!==undefined).length,1)
// Clique e arrasto reais do controlador, com a geometria DOM simulada.
maestroButton('Escrever texto').attrs.onClick()
await tick()
const maestroTextField=find((a,n)=>n.type==='input'&&a.placeholder==='Lembrete do maestro',maestroPanel())
maestroTextField.attrs['onUpdate:modelValue']('Respire')
await tick()
maestroButton('#2459b7').attrs.onClick()
await tick()
const maestroWorkspace=()=>find(a=>a.class?.split(' ').includes('workspace'),maestroRoot)
const pointerForMaestro=(x,y)=>{
  const note=find(a=>a['data-note']===0,maestroRoot)
  note.dataset={note:'0',maestroX:'0',maestroY:'0',maestroUnit:String(note.attrs['data-maestro-unit'])}
  note.appendChild=()=>{}
  const svg={querySelectorAll:()=>[note]}
  return {target:{closest:()=>svg},button:0,pointerId:17,clientX:x,clientY:y,stopPropagation(){},preventDefault(){}}
}
maestroWorkspace().attrs.onPointerdownCapture(pointerForMaestro(93,-44))
await tick()
assert.equal(maestroCalls.at(-1).marks[0].shape.type,'text')
assert.equal(maestroCalls.at(-1).marks[0].shape.text,'Respire')
assert.equal(maestroCalls.at(-1).marks[0].color,'#2459b7')
maestroButton('Desenhar').attrs.onClick()
await tick()
const oldCreateNS=document.createElementNS
document.createElementNS=()=>({setAttribute(){},remove(){}})
maestroWorkspace().attrs.onPointerdownCapture(pointerForMaestro(93,-44))
maestroWorkspace().attrs.onPointermoveCapture(pointerForMaestro(100,-38))
maestroWorkspace().attrs.onPointerupCapture(pointerForMaestro(108,-35))
await tick()
document.createElementNS=oldCreateNS
assert.equal(maestroCalls.at(-1).marks[0].shape.type,'draw')
assert(maestroCalls.at(-1).marks[0].shape.points.length>=2)
assert.equal(descend(maestroRoot,n=>n.attrs['data-maestro-mark']!==undefined).length,3)
const maestroCheck=(label)=>find((a,n)=>n.type==='label'&&dump(n).includes(label),maestroPanel()).children.find(n=>n.type==='input')
maestroCheck('Mostrar marcações').attrs['onUpdate:modelValue'](false)
await tick()
assert.equal(descend(maestroRoot,n=>n.attrs['data-maestro-mark']!==undefined).length,0)
maestroCheck('Mostrar marcações').attrs['onUpdate:modelValue'](true)
await tick()
find(a=>a.role==='tab'&&a['aria-label']==='Moderna',maestroRoot).attrs.onClick()
await tick();await tick()
assert.equal(maestroModernCalls.at(-1).includeMaestro,true)
maestroCheck('Mostrar marcações').attrs['onUpdate:modelValue'](false)
await tick();await tick()
assert(!maestroModernCalls.at(-1).includeMaestro)
find(a=>a.role==='tab'&&a['aria-label']==='Partitura',maestroRoot).attrs.onClick()
await tick()
maestroCheck('Mostrar marcações').attrs['onUpdate:modelValue'](true)
await tick()
for(let i=0;i<3;i++){
  maestroButton('Excluir marcação').attrs.onClick()
  await tick()
}
assert.equal(maestroCalls.at(-1).type,'remove')
assert.equal(descend(maestroRoot,n=>n.attrs['data-maestro-mark']!==undefined).length,0)
maestroApp.unmount()
window.__TAURI_INTERNALS__.invoke=maestroInvoke
incomingFile=null
console.log('Marcações: acesso pela barra, GABC avulso, círculo, texto, desenho, cor, visibilidade, vista moderna e remoção verificados.')
// O comando único de cifra abre o editor compartilhado e envia a alteração ao Rust.
initialStore.clear()
initialStore.set('notker.preferences',JSON.stringify({interfaceProfile:'beginner',checkUpdates:false, rhythm:true, playChords:true, chordVolume:125}))
initialStore.set('notker.shortcuts',JSON.stringify({'play.chords':'F8','play.rhythm':'F9'}))
const chordCalls=[]
let chordPage=original
incomingFile={name:'cifras.gabc',format:'gabc',view:view(original),path:'/tmp/cifras.gabc'}
const chordInvoke=window.__TAURI_INTERNALS__.invoke
window.__TAURI_INTERNALS__.invoke=async(command,args)=>{
  if (command === 'change_score' && args.operation?.kind === 'chord') {
    chordCalls.push(args.operation)
    const chord = { text: 'G7(♭9)', prefix: String.raw`\NotkerCifra{G7$(♭9$)}`, rubric: 'Solo', voicing: [-5, -1, 2, 5, 8] }
    chordPage = {
      ...chordPage,
      groups: chordPage.groups.map((g) => ({
        ...g,
        symbols: g.symbols.map((s) => s.kind === 'note' && s.index === args.operation.index
          ? { ...s, chord, extras: ['[alt:' + chord.prefix + ' Solo]'] }
          : s),
      })),
    }
    return view(chordPage)
  }
  if(command==='set_chord'){
    chordCalls.push(args)
    chordPage={...chordPage,groups:chordPage.groups.map((g,i)=>i===args.group?{
      ...g,
      lyric:g.lyric+String.raw`<alt>\NotkerCifra{C♯m7/G♯}</alt>`,
      chord:{text:'C♯m7/G♯',prefix:String.raw`\NotkerCifra{C♯m7/G♯}`,rubric:'',voicing:[-16,-11,-8,-1]},
    }:g)}
    return view(chordPage)
  }
  return chordInvoke(command,args)
}
const chordRoot=node('root'), chordApp=renderer.createApp(App)
chordApp.mount(chordRoot)
await tick();await tick()
const chordCommand=find((a,n)=>n.type==='button'&&a['data-action-id']==='lyrics.chord',chordRoot)
assert(chordCommand && !chordCommand.attrs.disabled)
chordCommand.attrs.onClick()
await tick()
const chordForm=()=>find(a=>a.role==='dialog'&&a['aria-label']==='Cifra',chordRoot)
assert(chordForm())
find((a,n)=>n.type==='input'&&a['aria-label']==='Cifra',chordForm()).attrs['onUpdate:modelValue']('C#m7/G#')
await tick()
chordForm().attrs.onSubmit({preventDefault(){}})
await tick();await tick()
assert.equal(chordCalls.length,1)
assert.equal(chordCalls[0].value,'C#m7/G#')
assert(chordPage.groups[chordCalls[0].group].symbols.some(s=>s.kind==='note'))
assert(find(a=>a['data-erase']==='chord:'+chordCalls[0].group,chordRoot))
assert(!chordForm())
const chordListenMenu = find((a,n)=>a['aria-haspopup']==='menu'&&n.text==='Ouvir', chordRoot)
chordListenMenu.attrs.onClick({detail:1})
await tick()
// Preferências e atalhos antigos não reativam recursos experimentais.
assert(!find((a,n)=>a.role==='menuitemcheckbox'&&n.children[1]?.text==='Tocar cifras', chordRoot))
assert(!find((a,n)=>a.role==='menuitemcheckbox'&&n.children[1]?.text==='Interpretação rítmica', chordRoot))
assert(!find(a=>a['data-action-id']==='play.chords', chordRoot))
assert(!find(a=>a.type==='range'&&a['aria-label']==='Volume do acompanhamento',chordRoot))
chordListenMenu.attrs.onClick({detail:1})
await tick()
find(a=>a['data-toolbar-tab']==='study',chordRoot).attrs.onClick()
await tick()
assert(!find(a=>a['data-action-id']==='play.chords'||a['data-action-id']==='play.rhythm',chordRoot))
find(a=>a['data-action-id']==='help.search',chordRoot).attrs.onClick()
await tick()
const chordPalette = find(a=>a.class?.split(' ').includes('palette'),chordRoot)
assert(chordPalette)
const chordQuery = find(a=>a.role==='combobox',chordPalette)
assert(chordQuery)
for (const query of ['Tocar cifras','Interpretação rítmica']) {
  chordQuery.attrs['onUpdate:modelValue'](query)
  await tick()
  assert(!find(a=>a.role==='option',chordPalette), query)
}
chordPalette.attrs.onKeydown({ key:'Escape', preventDefault(){}, stopPropagation(){} })
await tick()
await key('F8')
await key('F9')
const retainedSound = JSON.parse(initialStore.get('notker.preferences'))
assert.equal(retainedSound.rhythm,true)
assert.equal(retainedSound.playChords,true)
assert.equal(retainedSound.chordVolume,125)
find(a=>a['data-toolbar-tab']==='home',chordRoot).attrs.onClick()
await tick()
// A reprodução normal continua acessível e toca só a nota, mesmo com cifra.
const simplePlay = find(a=>a['data-action-id']==='play.toggle',chordRoot)
const beforePlay = tones.length
simplePlay.attrs.onClick()
await tick()
assert.equal(tones.length,beforePlay+1)
simplePlay.attrs.onClick()
await tick()
// A segunda nota do mesmo melisma usa uma diretiva dentro da música.
const beforeArrow = tones.length
await key('ArrowRight')
assert.equal(tones.length, beforeArrow + 1)
assert(Math.abs(tones.at(-1) - 261.63 * 2 ** (chordPage.groups.flatMap(g=>g.symbols).find(s=>s.kind==='note'&&s.index===1).semitones / 12)) < 0.1)
assert(find((a) => a['data-note'] === 1 && a.class.includes('selected'), chordRoot))
// A seleção e a edição compartilham a preferência de audição.
await key(',', { ctrlKey: true })
const chordSettings = find(a=>a['aria-labelledby']==='settings-title',chordRoot)
assert(chordSettings)
find(a=>a['data-settings-section']==='editing',chordSettings).attrs.onClick()
await tick()
const auditionPreference = find(a=>a.name==='audition',chordSettings)
assert(auditionPreference.attrs.checked)
auditionPreference.attrs.onChange({target:{checked:false}})
await tick()
find((a,n)=>n.type==='button'&&hasLabel(n,'Fechar'),chordSettings).attrs.onClick()
await tick()
const beforeMutedArrows = tones.length
await key('ArrowLeft')
await key('ArrowRight')
assert.equal(tones.length,beforeMutedArrows)
assert(find(a=>a['data-note']===1&&a.class.includes('selected'),chordRoot))
chordCommand.attrs.onClick()
await tick()
const innerField = find((a, n) => n.type === 'input' && a['aria-label'] === 'Cifra', chordForm())
assert(!find(a => a['aria-label'] === 'Apagar a cifra', chordForm()))
innerField.attrs['onUpdate:modelValue']('G7(b9)')
await tick()
chordForm().attrs.onSubmit({ preventDefault() {} })
await tick()
await tick()
assert.deepEqual(chordCalls[1], { type: 'noteExtra', index: 1, kind: 'chord', value: 'G7(b9)' })
assert(!chordForm())
// Ao selecionar, a faixa pode crescer e deslocar a cifra antes do segundo clique.
const chordLabel = find((a) => a['data-erase'] === 'chordNote:1', chordRoot)
const chordSheet = find((a) => a.class?.split(' ').includes('sheet'), chordRoot)
assert(chordLabel && chordSheet)
const chordPointer = { isPrimary: true, button: 0, pointerId: 34, clientX: 290, clientY: 35, preventDefault() {} }
for (const detail of [1, 2]) {
  const target = detail === 1 ? { closest: (s) => s === '[data-erase]' ? chordLabel : null } : chordSheet
  const event = { ...chordPointer, target, detail }
  chordSheet.attrs.onPointerdown(event)
  chordSheet.attrs.onPointerup(event)
  await tick()
}
chordSheet.attrs.onDblclick({ ...chordPointer, target: chordSheet })
await tick()
assert(chordForm() && find(a => a['aria-label'] === 'Apagar a cifra', chordForm()))
chordApp.unmount()
window.__TAURI_INTERNALS__.invoke=chordInvoke
incomingFile=null
console.log('Cifras: comando da barra, edição por sílaba e por nota do melisma e projeção verificadas.')
// Git e arquivos recebidos usam o documento salvo e o mesmo fluxo de confirmação.
{
initialStore.clear()
initialStore.set('notker.preferences', JSON.stringify({interfaceProfile:'beginner',checkUpdates:false}))
const previousWindow = globalThis.window
globalThis.window = Object.assign(new EventTarget(), { innerWidth: 1400, innerHeight: 900,
  __TAURI_INTERNALS__: previousWindow.__TAURI_INTERNALS__,
  __TAURI_EVENT_PLUGIN_INTERNALS__: previousWindow.__TAURI_EVENT_PLUGIN_INTERNALS__ })
const fileRoot=node('root'), fileApp=renderer.createApp(App)
const originalInvoke=window.__TAURI_INTERNALS__.invoke
const originalTransform=window.__TAURI_INTERNALS__.transformCallback
const callbacks=new Map(), eventCallbacks=new Map()
let callbackId=0, receivedCalls=0, copiedCalls=0, gitCalls=0, blameCalls=0
let received={name:'git.gabc',format:'gabc',view:view(study),path:'/tmp/git.gabc'}
window.__TAURI_INTERNALS__.transformCallback=fn=>{callbacks.set(++callbackId,fn);return callbackId}
window.__TAURI_INTERNALS__.invoke=async(command,args)=>{
  if(command==='plugin:event|listen') {eventCallbacks.set(args.event,callbacks.get(args.handler));return args.handler}
  if(command==='incoming_file'){receivedCalls++;return received}
  if(command==='git_line_blame'){
    blameCalls++
    assert.equal(args.path,'/tmp/git.gabc')
    assert(args.line>0 && typeof args.text==='string')
    return {state:'committed',author:'Autor Teste',timestamp:1798675200,timezone:'+0000',commit:'abc12345'.repeat(5),summary:'Revisão de teste'}
  }
  if(command==='git_document'){
    gitCalls++
    return {state:'ready',root:'/tmp/repo',branch:'main',status:' M git.gabc',history:'abc 2026-12-31 Inicial',staged:'',unstaged:'+ A(h)',truncated:false}
  }
  if(command==='open_dropped_copy'){
    copiedCalls++
    assert.equal(args.name,'copia.gabc')
    return {name:'copia.gabc',format:'gabc',view:view(study)}
  }
  return originalInvoke(command,args)
}
fileApp.mount(fileRoot)
await tick();await tick()
find(a=>a['data-toolbar-tab']==='project',fileRoot).attrs.onClick()
await tick()
const gitButton=()=>find((a,n)=>n.type==='button'&&a['data-action-id']==='file.git',fileRoot)
assert(gitButton()&&!gitButton().attrs.disabled)
gitButton().attrs.onClick()
await tick();await tick()
const gitBox=()=>find(a=>a['aria-labelledby']==='git-title',fileRoot)
assert(gitBox() && dump(gitBox()).includes('main') && dump(gitBox()).includes('+ A(h)'))
assert(dump(gitBox()).includes('O Git mostra a versão salva'))
assert.equal(gitCalls,1)
find((a,n)=>n.type==='button' && dump(n).includes('Fechar'),gitBox()).attrs.onClick()
await tick()
assert(!gitBox())
find(a=>a['aria-label']==='Dividido',fileRoot).attrs.onClick()
await tick(); await tick()
await new Promise(resolve=>setTimeout(resolve,350))
await tick()
assert(blameCalls>0)
const lineBlame = find(a=>a.class==='line-blame',fileRoot)
assert(lineBlame && dump(lineBlame).includes('Autor Teste') && dump(lineBlame).includes('abc12345'))
find(a=>a['aria-label']==='Partitura',fileRoot).attrs.onClick()
await tick()
received={name:'novo.gabc',format:'gabc',view:view(original),path:'/tmp/novo.gabc'}
answer='cancel'
eventCallbacks.get('incoming-file')({payload:null})
await tick();await tick()
assert.equal(receivedCalls,1)
answer='discard'
eventCallbacks.get('incoming-file')({payload:null})
await tick();await tick()
assert.equal(receivedCalls,2)
assert(gitButton()&&!gitButton().attrs.disabled)
eventCallbacks.get('file-drop-error')({payload:'Solte um arquivo por vez.'})
await tick()
assert(dump(fileRoot).includes('Solte um arquivo por vez.'))
// Fallback de File do WebView2: o original não fica vinculado ao Salvar.
const navigatorDescriptor=Object.getOwnPropertyDescriptor(globalThis,'navigator')
Object.defineProperty(globalThis,'navigator',{configurable:true,value:{userAgent:'Windows'}})
const fileReader=globalThis.FileReader
globalThis.FileReader=class {
  readAsDataURL(){this.result='data:application/octet-stream;base64,JSUK';this.onload()}
}
window.dispatchEvent(Object.assign(new Event('drop',{cancelable:true}),{dataTransfer:{types:['Files'],files:[{name:'copia.gabc',size:3}]}}))
await tick();await tick()
assert.equal(copiedCalls,1)
assert(gitButton().attrs.disabled)
// Linux/macOS: também há recuperação por File se o handler nativo não emitir caminho.
Object.defineProperty(globalThis,'navigator',{configurable:true,value:{userAgent:'Linux'}})
const externalDrop=()=>window.dispatchEvent(Object.assign(new Event('drop',{cancelable:true}),{dataTransfer:{types:['Files'],files:[{name:'copia.gabc',size:3}]}}))
await new Promise(resolve=>setTimeout(resolve,320))
externalDrop()
await new Promise(resolve=>setTimeout(resolve,280))
await tick();await tick()
assert.equal(copiedCalls,2)
// O caminho nativo tem prioridade: não abrir uma segunda cópia ao receber ambos.
externalDrop()
eventCallbacks.get('incoming-file')({payload:null})
await new Promise(resolve=>setTimeout(resolve,280))
await tick();await tick()
assert.equal(copiedCalls,2)
assert.equal(receivedCalls,3)
globalThis.FileReader=fileReader
if(navigatorDescriptor)Object.defineProperty(globalThis,'navigator',navigatorDescriptor)
else delete globalThis.navigator
fileApp.unmount()
window.__TAURI_INTERNALS__.invoke=originalInvoke
window.__TAURI_INTERNALS__.transformCallback=originalTransform
globalThis.window=previousWindow
incomingFile=null
console.log('Git: histórico, alterações, arquivos não salvos; soltar: confirmação, erro e cópia verificados.')
}
// Nas barras a reprodução respira. A mínima não para, e depois da última nota não há espera.
const breathing = await import('../target/drag/playback.mjs')
const sung = (...signs) => [
  { symbols: [{ kind: 'note', index: 0 }, ...signs.map((sign) => ({ kind: 'division', sign }))] },
  { symbols: [{ kind: 'note', index: 1 }, { kind: 'division', sign: '::' }] },
]
for (const [signs, beats] of [
  [[], undefined], [[','], 0], [['`'], 0], [[';'], 0.5], [[';3'], 0.5], [[':'], 1], [[':?'], 1],
  [['::'], 2], [[';', ':'], 1],
])
  assert.equal(breathing.breaths(sung(...signs)).get(0), beats, signs.join())
const waits = []
const realTimeout = globalThis.setTimeout
globalThis.setTimeout = (run, ms) => (waits.push([run, ms]), 0)
const sungNotes = shallowRef([{ index: 0, semitones: 0 }, { index: 1, semitones: 2, mora: 'a' }])
const transpose = ref(0)
const stableGroups = sung(':')
stableGroups[0].chord = { voicing: [0,4,7] }
const player = breathing.usePlayback(sungNotes, () => stableGroups, ref(0), transpose, 60,
  () => true, () => true, () => 2)
assert(!player.canPlayChords.value)
const simpleTones = tones.length
await player.toggle()
transpose.value = -2
waits[0][0]()
assert.equal(tones.at(-1), 261.63)
waits[1][0]()
globalThis.setTimeout = realTimeout
// Uma nota e a pausa da maior; depois, a nota com mora, sem a pausa da final.
assert.deepEqual(waits.map(([, ms]) => ms), [2000, 2000])
assert.equal(tones.length, simpleTones + 2)
assert(!player.playing.value)
transpose.value = 12
await player.audition(Promise.resolve(sungNotes.value[1]))
assert(Math.abs(tones.at(-1) - 587.33) < 0.1)
transpose.value = -12
await player.toggle({ first: 1, last: 1 })
assert(Math.abs(tones.at(-1) - 146.83) < 0.1)
player.stop()

// A projeção real resolve as cifras escritas, inclusive uma mudança interna.
{
const experimental = await import('../target/drag/experimental-playback.mjs')
const projectedNotes = playbackScore.groups.flatMap(g => g.symbols.filter(s => s.kind === 'note'))
const harmonies = experimental.chordTimeline(playbackScore.groups)
assert.equal(harmonies.has(0), false)
assert.deepEqual(harmonies.get(1), [-20, -12, -5])
assert.deepEqual(harmonies.get(2), harmonies.get(1))
assert.deepEqual(harmonies.get(3), [-5, -1, 2, 5, 8])
assert.deepEqual(harmonies.get(4), harmonies.get(3))
assert.deepEqual(harmonies.get(5), harmonies.get(3))
assert.equal(harmonies.has(6), false)
assert.equal(harmonies.has(7), false)
assert.deepEqual(harmonies.get(8), [-10, -7, -3])

// Relógio de áudio independente dos timers e instrumentação de ondas periódicas.
const audioNodes = [], waves = [], tasks = new Map()
let time = 0, serial = 0
const realClear = globalThis.clearTimeout
const oldAudio = globalThis.AudioContext
globalThis.setTimeout = (run, ms) => (tasks.set(++serial, { run, at: time + ms / 1000 }), serial)
globalThis.clearTimeout = id => tasks.delete(id)
const parameter = () => ({ value: 0, ramps: [], setValueAtTime() {}, linearRampToValueAtTime(value, time) { this.ramps.push({ value, time }) } })
globalThis.AudioContext = class {
  get currentTime() { return time }
  sampleRate = 48000
  destination = {}
  async resume() {}
  createGain() { return { gain: parameter(), connect(output) { this.output = output }, disconnect() {} } }
  createPeriodicWave(real, imaginary) {
    const wave = { real: [...real], imaginary: [...imaginary] }
    waves.push(wave)
    return wave
  }
  createOscillator() {
    const node = {
      frequency: parameter(), detune: parameter(), wave: null, end: Infinity,
      setPeriodicWave(wave) { this.wave = wave },
      connect(v) { this.volume = v; return v }, disconnect() {},
      start(at) { this.startTime = at; audioNodes.push(this) },
      stop(at = time) { this.end = at },
    }
    return node
  }
}
const advance = () => {
  const [id, task] = tasks.entries().next().value
  time = task.at
  for (const n of audioNodes)
    if (n.end <= time && !n.ended) { n.ended = true; n.onended?.() }
  tasks.delete(id)
  task.run()
}
const pitchOf = n => Math.round(12 * Math.log2(n.frequency.value / 261.63))
const started = at => audioNodes.filter(n => n.startTime === at)
const organVolume = ref(1)
const enabledChords = ref(true), shift = ref(0), playbackNotes = shallowRef(projectedNotes)
const accompaniment = experimental.useExperimentalPlayback(playbackNotes, () => playbackScore.groups, ref(0), shift, 60, () => false, () => enabledChords.value, () => organVolume.value)
assert(accompaniment.canPlayChords.value)
await accompaniment.toggle({ first: 0, last: 8 })
assert.equal(started(0).length, 1) // sem cifra anterior
advance()
const firstVoice = started(0)[0]
const firstOrgan = started(1)
assert.deepEqual(firstOrgan.map(pitchOf), harmonies.get(1).map(p => p + 12))
assert(firstOrgan.every(n => n.end === 2.25)) // limite se a UI parar de avançar
const organBus = firstOrgan[0].volume.output
assert.equal(organBus.gain.value, 1)
assert(firstOrgan.every(n => n.volume.output === organBus))
assert.notEqual(firstVoice.volume.output, organBus)
organVolume.value = 1.4
assert.equal(organBus.gain.value, 1.4) // ajusta acorde já sustentado
organVolume.value = 0
assert.equal(organBus.gain.value, 0)
organVolume.value = 1
assert.notDeepEqual(firstVoice.wave.imaginary, firstOrgan[0].wave.imaginary)
assert(waves.every(w => w.imaginary[0] === 0 && w.imaginary.every(Number.isFinite)))
// Um único registro flautado: fundamental dominante, sem mistura brilhante.
assert(firstOrgan.every(n => n.wave.imaginary[1] === 1
  && n.wave.imaginary.slice(2).every(v => Math.abs(v) < 0.07)))
assert(Math.abs(firstOrgan.reduce((sum, n) => sum + n.volume.gain.ramps[0].value, 0) - 0.09) < 1e-8)
advance()
assert.equal(started(2).length, 0) // voz e órgão sem reataque
assert(firstOrgan.every(n => n.end === 3.25))
advance()
assert.deepEqual(started(3).map(pitchOf), harmonies.get(3).map(p => p + 12))
assert(firstOrgan.every(n => n.end <= 3.04))
const secondOrgan = started(3)
advance()
assert.equal(started(4).length, 0)
assert.equal(firstVoice.end, 5) // a voz respira junto com o órgão
assert(secondOrgan.every(n => n.end === 5)) // pausa de maior até o tempo 6
advance()
assert.equal(time, 6)
assert.deepEqual(started(6).slice(1).map(pitchOf), harmonies.get(5).map(p => p + 12))
const secondVoice = started(6)[0]
assert(secondVoice.end === 8.25) // mora, com margem de segurança para continuidade
advance()
assert.equal(time, 8)
assert.equal(started(8).length, 0) // cifra não interpretável não inventa acorde, voz contínua
advance()
assert.equal(started(9).length, 0)
advance()
assert.deepEqual(started(10).map(pitchOf), harmonies.get(8).map(p => p + 12))
advance()
assert(!accompaniment.playing.value)
assert.equal(tasks.size, 0)

// Seleção no meio do melisma recupera a cifra anterior e transpõe todas as vozes.
shift.value = 2
const beforeRange = audioNodes.length
await accompaniment.toggle({ first: 2, last: 3 })
assert.deepEqual(audioNodes.slice(beforeRange + 1).map(pitchOf), harmonies.get(2).map(p => p + 14))
enabledChords.value = false
assert(audioNodes.slice(beforeRange + 1).every(n => n.end === time))
advance()
assert.equal(audioNodes.filter(n => n.startTime === time).length, 0)
accompaniment.stop()
assert.equal(tasks.size, 0)
assert(audioNodes.every(n => n.end <= time))
enabledChords.value = true
const beforeStop = audioNodes.length
await accompaniment.toggle({ first: 3, last: 3 })
assert.equal(audioNodes.length, beforeStop + 1 + harmonies.get(3).length)
accompaniment.stop()
assert(audioNodes.slice(beforeStop).every(n => n.end === time))
// Edição/abertura invalida a reprodução de ambos os timbres.
await accompaniment.toggle({ first: 1, last: 3 })
playbackNotes.value = []
assert(!accompaniment.playing.value && tasks.size === 0)
assert(audioNodes.every(n => n.end <= time))
// WebView sem ondas personalizadas: ainda toca ambos os instrumentos.
const FullAudio = globalThis.AudioContext
globalThis.AudioContext = class extends FullAudio { createPeriodicWave = undefined }
const fallback = experimental.useExperimentalPlayback(shallowRef(projectedNotes), () => playbackScore.groups, ref(1), ref(0), 60, () => false, () => true)
const beforeFallback = audioNodes.length
await fallback.toggle({ first: 1, last: 1 })
assert.equal(audioNodes[beforeFallback].type, 'sine')
assert(audioNodes.slice(beforeFallback + 1).every(n => n.type === 'sine'))
fallback.stop()
// WebView com AudioBuffer: dois registros da mesma vogal, afinados, com loop.
// O órgão é sintetizado e permanece exatamente uma oitava acima.
const decoded = []
globalThis.AudioContext = class extends FullAudio {
  async decodeAudioData(bytes) {
    const header = new DataView(bytes)
    assert.equal(header.getUint32(0), 0x52494646) // RIFF
    assert.equal(header.getUint32(8), 0x57415645) // WAVE
    assert.equal(header.getUint16(22, true), 1)
    const rate = header.getUint32(24, true)
    assert.equal(rate, 24000)
    const samples = new Int16Array(bytes, 44)
    const rms = Math.sqrt(samples.slice(rate * 0.4).reduce((acc, x) => acc + (x / 32768) ** 2, 0) / (samples.length - rate * 0.4))
    assert(rms >= 0.18 && rms <= 0.24, rms)
    const root = [-11.804, 0.104][decoded.length % 2]
    // Check that the actual recorded waveform agrees with its tuning metadata.
    const period = rate / (261.63 * 2 ** (root / 12))
    const at = Math.round(rate * 0.55), frames = Math.round(rate * 0.16)
    const corr = lag => {
      let ab = 0, aa = 0, bb = 0
      for (let i = at; i < at + frames; i++) {
        const a = samples[i], b = samples[i + lag]
        ab += a*b; aa += a*a; bb += b*b
      }
      return ab / Math.sqrt(aa*bb)
    }
    const lags = Array.from({ length: Math.ceil(period * 0.2) + 1 },
      (_, i) => Math.round(period * 0.9) + i)
    const best = lags.reduce((a, b) => corr(a) > corr(b) ? a : b)
    assert(Math.abs(12 * Math.log2(period / best)) < 0.5, 'Afinação da amostra')
    assert(corr(best) > 0.9, 'Vogal sustentada')
    const buffer = { duration: samples.length / rate, root }
    decoded.push(buffer)
    return buffer
  }
  createBufferSource() {
    return {
      playbackRate: parameter(), detune: parameter(), end: Infinity, loop: false,
      connect(v) { this.volume = v; return v }, disconnect() {},
      start(at) { this.startTime = at; audioNodes.push(this) },
      stop(at = time) { this.end = at },
    }
  }
}
const sampleSelection = ref(1), sampleShift = ref(-12)
const sampled = experimental.useExperimentalPlayback(shallowRef(projectedNotes), () => playbackScore.groups, sampleSelection, sampleShift, 60, () => false, () => true)
const beforeSample = audioNodes.length
await sampled.toggle({ first: 1, last: 2 })
assert.equal(decoded.length, 2)
const sources = audioNodes.slice(beforeSample)
const vocals = sources.filter(n => n.buffer), organs = sources.filter(n => !n.buffer)
assert.equal(organs.length, 3)
assert.equal(vocals.length, 1)
assert(vocals.every(n => n.loop && n.loopStart === 0.4 && n.loopEnd === n.buffer.duration))
const samplePitch = n => Math.round(n.buffer.root + 12 * Math.log2(n.playbackRate.value))
assert(vocals.every(n => samplePitch(n) === projectedNotes[1].semitones - 12))
assert.deepEqual(organs.map(pitchOf), harmonies.get(1)) // -12 do tom, +12 do órgão
assert(Math.abs(vocals.reduce((sum, n) => sum + n.volume.gain.ramps[0].value ** 2, 0) - 0.25) < 1e-8)
assert(Math.abs(organs.reduce((sum, n) => sum + n.volume.gain.ramps[0].value, 0) - 0.09) < 1e-8)
advance()
assert.equal(audioNodes.slice(beforeSample).filter(n => !n.buffer).length, 3) // sem reataque do órgão
assert.equal(audioNodes.slice(beforeSample).filter(n => n.buffer).length, 1) // nem da voz
sampled.stop()
assert(sources.every(n => n.end <= time))
await sampled.toggle({ first: 1, last: 1 })
assert.equal(decoded.length, 2)
sampled.stop()
// Na audição isolada, o registro grave evita baixar demais a amostra de dó central.
for (const semitones of [-19, -7, -5, 0, 12]) {
  sampleShift.value = semitones - projectedNotes[1].semitones
  const start = audioNodes.length
  await sampled.audition(Promise.resolve(projectedNotes[1]))
  const layers = audioNodes.slice(start)
  assert.equal(layers.length, 1)
  assert.equal(layers[0].buffer, decoded[semitones <= -5 ? 0 : 1])
  assert.equal(samplePitch(layers[0]), semitones)
  sampled.stop()
}

// Fá3–sol3, nota repetida, barra mínima sem pausa, barra maior com pausa.
// Um único buffer por frase, escolhido pelo registro de todas as notas;
// repercussão real nas notas iguais e legato nas alturas diferentes.
const legatoNotes = shallowRef([-7, -5, -5, -3, 7, 5].map((semitones, index) => ({ index, semitones, kind: 'note' })))
const legatoGroups = () => [{ symbols: [
  legatoNotes.value[0], { kind: 'division', sign: ',' },
  legatoNotes.value[1], legatoNotes.value[2], legatoNotes.value[3],
  { kind: 'division', sign: ':' },
  legatoNotes.value[4], legatoNotes.value[5],
] }]
const legato = experimental.useExperimentalPlayback(legatoNotes, legatoGroups, ref(0), ref(0), 60)
const beforeLegato = audioNodes.length, legatoStart = time
await legato.toggle({ first: 0, last: 5 })
assert.equal(decoded.length, 4) // duas decodificações em cada contexto
const held = audioNodes[beforeLegato]
assert.equal(samplePitch(held), -7)
assert.equal(held.buffer, decoded[2]) // frase grave usa C3
assert.equal(held.end, legatoStart + 1.25)
assert.deepEqual(held.volume.gain.ramps.map(r => r.value), [0.5])
advance()
assert.equal(audioNodes.length, beforeLegato + 1)
assert.equal(held.end, legatoStart + 2.25)
assert.equal(Math.round(held.buffer.root + 12 * Math.log2(held.playbackRate.ramps.at(-1).value)), -5)
assert(Math.abs(held.playbackRate.ramps.at(-1).time - (legatoStart + 1.012)) < 1e-8)
// Nenhum novo ataque ao chegar ao sol; a soltura é preparada apenas
// no final deste sol, para a nota igual seguinte.
assert.deepEqual(held.volume.gain.ramps.map(r => r.value), [0.5, 0])
assert.equal(held.volume.gain.ramps.at(-1).time, legatoStart + 2)
advance()
assert.equal(audioNodes.length, beforeLegato + 1)
assert.deepEqual(held.volume.gain.ramps.map(r => r.value), [0.5, 0, 0.5])
assert(Math.abs(held.volume.gain.ramps.at(-1).time - (legatoStart + 2.032)) < 1e-8) // reataque no pulso
assert.equal(held.buffer, decoded[2])
advance()
assert.equal(held.end, legatoStart + 4)
assert.equal(held.buffer, decoded[2]) // lá isolado escolheria C4, mas a frase conserva C3
assert.deepEqual(held.volume.gain.ramps.map(r => r.value), [0.5, 0, 0.5, 0])
assert.equal(held.volume.gain.ramps.at(-1).value, 0)
assert.equal(held.volume.gain.ramps.at(-1).time, legatoStart + 4)
advance()
assert.equal(time, legatoStart + 5) // um tempo de respiração
assert.equal(audioNodes.length, beforeLegato + 2)
const nextVoice = audioNodes.at(-1)
assert.equal(nextVoice.buffer, decoded[3]) // só troca na respiração
assert.notEqual(nextVoice.buffer, held.buffer)
assert.equal(samplePitch(nextVoice), 7)
advance()
assert.equal(audioNodes.length, beforeLegato + 2)
assert.equal(nextVoice.end, legatoStart + 7)
assert.equal(nextVoice.volume.gain.ramps.at(-1).value, 0)
advance()
assert(!legato.playing.value && tasks.size === 0)
assert(audioNodes.slice(beforeLegato).every(n => n.end <= time))
const onlyHigh = audioNodes.length
await legato.toggle({ first: 3, last: 3 }) // só lá: não herda a decisão da frase inteira
assert.equal(audioNodes[onlyHigh].buffer, decoded[3])
legato.stop()

// Notas sobrepostas ainda soam simultaneamente sem interromper a voz principal.
const overlayNotes = shallowRef([
  { index: 0, semitones: 0, overlay: true }, { index: 1, semitones: 7 },
  { index: 2, semitones: 2 },
])
const overlayPlayer = experimental.useExperimentalPlayback(overlayNotes, () => [], ref(0), ref(0), 60)
const overlayStart = audioNodes.length
await overlayPlayer.toggle({ first: 0, last: 2 })
const [main, extra] = audioNodes.slice(overlayStart)
assert.equal(main.startTime, extra.startTime)
assert.equal(main.buffer, extra.buffer)
assert.equal(samplePitch(main), 0)
assert.equal(samplePitch(extra), 7)
advance()
assert.equal(audioNodes.length, overlayStart + 2)
assert.equal(Math.round(main.buffer.root + 12 * Math.log2(main.playbackRate.ramps.at(-1).value)), 2)
advance()
assert(!overlayPlayer.playing.value)
globalThis.AudioContext = oldAudio
globalThis.setTimeout = realTimeout
globalThis.clearTimeout = realClear
console.log('Áudio: síntese distinta, cifras por nota/sílaba, inversões, sustentação, pausas, seleção, transposição, parada e fallback conferidos.')
}

console.log('Criação da partitura, rascunho inicial, PDF (cancelar e gravar), LaTeX e reabertura verificados.')
console.log('Também verificados: entrada em GABC, quebras, sinais em trechos, modos, metadados, anotações e busca regex.')
console.log(
  'Arrasto, prévia, cancelamento, áudio e seleção de ' +
    notes.length +
    ' notas em três níveis de zoom verificados. Paleta, menu, passagens, letra, seleção GABC, diagnósticos, busca, impressão e camadas NABC verificados.',
)
