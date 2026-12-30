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
const sources = [
  ...files,
  'examples/glifos.gabc',
  labPath,
  insertedPath,
  barredPath,
  brokenPath,
  'examples/quilisma-porrectus.gabc',
  'examples/edicao-07-nabc.gabc',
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

const [original, up, down, ledger, study, lab, inserted, barred, lines, bass, aligned, nabc] = pages.map(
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
// Sem resposta, o app começa no editor; null leva à tela inicial.
let incomingFile
let source = readFileSync(insertedPath, 'utf8')
let delayCode
const codeEdits = []
let late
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
window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} }
window.__TAURI_INTERNALS__ = {
  metadata: { currentWindow: { label: 'main' } },
  transformCallback: () => 1,
  async invoke(command, args) {
    switch (command) {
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
      case 'project_change':
        assert.equal(args.operation.type, 'convert')
        projectConversions++
        return { ...view(original), project: [['Missa', 1]] }
      case 'open_file':
        if (openedProject) return { name: 'missa.notker', format: 'notker', view: { ...view(original), pages: [original, lab], project: [['Missa', 2]] } }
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
      frequency: {},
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
    style: {},
    clientWidth: 920,
    getRootNode: () => document,
    setSelectionRange(start, end) {
      this.selectionStart = start
      this.selectionEnd = end
    },
    scrollTop: 0,
    focus() {},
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
      }
    },
    closest: () => null,
    scrollTo() {},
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
  createElement: node,
  createText: node,
  createComment: node,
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
  byClass('sheet').attrs['on' + type]({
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
assert(ribbonAction('play.rhythm'))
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
// Arraste uma nota diferente da seleção atual e inverta a ordem de chegada
// das duas prévias para garantir que a resposta atrasada seja ignorada.
fire('Pointerdown', point(0))
fire('Pointerup', point(0))
await tick()
assert.equal(byClass('selected').attrs['data-note'], 0)
fire('Pointerdown', p)
fire('Pointermove', p, 2)
await tick()
fire('Pointermove', p, 1)
await tick()
late(down.groups[1])
await tick()
assert(byClass('projected'))
assert(point(1).clientY < p.clientY)
assert.deepEqual(edits, [])
assert.deepEqual(tones, [])
assert.deepEqual(previews.at(-1), { piece: 0, group: 1, index: 1, delta: 1 })
fire('Pointerup', p, 1)
await tick()
assert.deepEqual(edits, [{ piece: 0, index: 1, edit: { type: 'step', value: 1 } }])
assert.equal(tones.length, 1)
assert(Math.abs(tones[0] - 493.89) < 0.1)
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
assert.equal(tones.length, 1)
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
// A impressão e os anexos não substituem a peça ou a seleção do editor.
const beforePrint = field().attrs.value
await key('p', { ctrlKey: true })
assert(byClass('print-preview'))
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
// Com a Mão, clique e teclado não mudam nada. Esc volta a selecionar.
action('Mão')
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
// Pinça no Windows e Ctrl + rolagem: só a partitura muda de tamanho, e a janela nunca.
const shownZoom = () => Number(find((a) => a.title === 'Restaurar zoom (Ctrl+0)').text.match(/\d+/)[0])
const wheel = async (over, deltaY) => {
  document.elementFromPoint = () => over
  const before = globalThis.requestAnimationFrame
  globalThis.requestAnimationFrame = (draw) => (queueMicrotask(draw), 1)
  const event = Object.assign(new Event('wheel', { cancelable: true }), {
    ctrlKey: true, deltaMode: 0, deltaY, clientX: 400 + deltaY, clientY: 300,
  })
  window.dispatchEvent(event)
  await tick()
  globalThis.requestAnimationFrame = before
  assert(event.defaultPrevented)
  return shownZoom()
}
const initialZoom = shownZoom()
const larger = await wheel(byClass('sheet'), -15)
assert(larger > initialZoom && larger <= initialZoom * 1.12)
assert.equal(await wheel(body, -90), larger)
assert(await wheel(byClass('sheet'), 400) < larger)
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
opened = structuredClone(lab)
await openFile()
await clickKey('lyric:1')
assert(boxes() >= 1 && !byClass('selected') && !byClass('inline-lyric'))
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
// A capitular é um elemento só dela: o clique abre o menu, e tirá-la não muda o texto.
await openLines()
const initialMenu = () => find((a) => a.role === 'dialog' && a['aria-label'] === 'Capitular')
const capital = () => find((a) => a['data-erase'] === 'initial')
assert(capital() && !initialMenu())
await clickKey('initial')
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
assert(find((a, n) => n.type === 'pre' && n.text?.includes('Último erro: disco cheio')))
assert(byText('Abrir no e-mail'))
saveError = undefined
app.unmount()
// Sem arquivo, a tela inicial vem antes do editor e só libera o que faz sentido nela.
incomingFile = null
const welcomeRoot = node('root')
const fresh = renderer.createApp(App)
fresh.mount(welcomeRoot)
await tick()
const newCard = () => find((a, n) => a.class === 'card primary', welcomeRoot)
const sheetShown = () => !!find((a) => a.class?.split(' ').includes('sheet'), welcomeRoot)
assert(newCard() && !sheetShown())
const sent = commands.length
window.dispatchEvent(Object.assign(new Event('keydown'), { key: 's', ctrlKey: true }))
window.dispatchEvent(Object.assign(new Event('keydown'), { key: 'Insert' }))
await tick()
assert.equal(commands.length, sent)
newCard().attrs.onClick()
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
find(a => a['data-toolbar-tab'] === 'project', welcomeRoot).attrs.onClick()
await tick()
const printProject = find((a, n) => n.type === 'button' && a['data-action-id'] === 'project.printAll', welcomeRoot)
assert(!printProject.attrs.disabled)
printProject.attrs.onClick()
await tick()
const printOptions = find(a => a.class?.split(' ').includes('print-options'), welcomeRoot)
assert.equal(printOptions.children.filter(n => n.attrs.class === 'entry').length, 2)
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
const player = breathing.usePlayback(sungNotes, () => sung(':'), ref(0), transpose, 60)
await player.toggle()
transpose.value = -2
waits[0][0]()
assert.equal(tones.at(-1), 261.63)
waits[1][0]()
globalThis.setTimeout = realTimeout
// Uma nota e a pausa da maior; depois, a nota com mora, sem a pausa da final.
assert.deepEqual(waits.map(([, ms]) => ms), [2000, 2000])
assert(!player.playing.value)
transpose.value = 12
await player.audition(Promise.resolve(sungNotes.value[1]))
assert(Math.abs(tones.at(-1) - 587.33) < 0.1)
transpose.value = -12
await player.toggle({ first: 1, last: 1 })
assert(Math.abs(tones.at(-1) - 146.83) < 0.1)
player.stop()

console.log('Também verificados: entrada em GABC, quebras, sinais em trechos, modos, metadados, anotações e busca regex.')
console.log(
  'Arrasto, prévia, cancelamento, áudio e seleção de ' +
    notes.length +
    ' notas em três níveis de zoom verificados. Paleta, menu, passagens, letra, seleção GABC, diagnósticos, busca, impressão e camadas NABC verificados.',
)
