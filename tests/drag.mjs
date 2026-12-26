// Monte o editor Vue sem janela. Use a projeção real do Rust e simule a
// ponte Tauri, a captura do ponteiro, a transformação SVG e a saída de áudio.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { build } from 'vite'
import { createRenderer, markRaw, nextTick } from 'vue'

const dir = 'target/drag'
await build({
  logLevel: 'error',
  build: {
    outDir: dir,
    lib: { entry: 'ui/App.vue', formats: ['es'], fileName: () => 'app.mjs' },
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

const [original, up, down, ledger, study, lab, inserted, barred, lines, aligned, nabc] = pages.map(
  ([page]) => page,
)
const positions = new Map(sources.map((path, i) => [readFileSync(path, 'utf8'), pages[i][1]]))
const edits = [],
  tones = [],
  previews = []
const view = (page) => ({ pages: [page], dirty: page !== original, canUndo: page !== original })
const commands = []
let opened = study
// Sem resposta, o app começa no editor; null leva à tela inicial.
let incomingFile
let source = readFileSync(insertedPath, 'utf8')
let delayCode
const codeEdits = []
let late
let saveError
globalThis.HTMLSelectElement =
  globalThis.HTMLInputElement =
  globalThis.HTMLTextAreaElement =
    class {}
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
        return [original, lab]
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
        return view(args.redo ? up : original)
      case 'edit_passage':
        commands.push(args)
        return [view(study), args.first, args.last]
      case 'change_score':
      case 'set_lyrics':
      case 'set_metadata':
        commands.push(args)
        return view(study)
      case 'open_file':
        return { name: opened.title + '.gabc', format: 'gabc', view: view(opened) }
      case 'save_score':
        if (saveError) throw saveError
        commands.push(args)
        return { name: 'salvo.gabc', count: 1 }
      case 'confirm_discard':
        return true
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
    querySelector: () => null,
    closest: () => null,
    scrollTo() {},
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
  querySelector: (selector) => (selector === 'body' ? body : null),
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
const action = (title) => find((a) => a.title?.startsWith(title)).attrs.onClick()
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
const p = point(1)
// O painel lateral começa recolhido, com um ícone para cada grupo, e nunca some.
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

action('Abrir (')
await tick()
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
const byText = (text) => find((a, n) => n.type === 'button' && n.text?.trim().startsWith(text))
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

const start = point(0)
fire('Pointerdown', { ...start, clientX: start.clientX - 22 })
fire('Pointermove', point(13))
await nextTick()
assert(ranged(0) && ranged(13) && !ranged(14))
fire('Pointerup', point(13))
await tick()
assert(ranged(0) && ranged(13))
await key('Escape')
fire('Pointerdown', point(16), 0, { shiftKey: true })
fire('Pointerup', point(16))
await tick()
assert(ranged(13) && ranged(16) && !ranged(17))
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
  find((a) => a.title?.startsWith('Inserir ' + name)).attrs.onClick({})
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
context(1)
await tick()
assert(byClass('popup'))
assert(ranged(1) && !ranged(0))
byText('Neuma').attrs.onClick()
await tick()
assert(ranged(0) && ranged(1))
byText('Auctus ↑').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, { type: 'mark', sign: '<', index: 1 })
assert(!byClass('popup'))
context(1)
await tick()
byText('Sílaba').attrs.onClick()
await tick()
byText('Comentários').attrs.onClick()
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
action('Abrir (')
await tick()
find((a) => a.title?.startsWith('Inserir Virga')).attrs.onClick({})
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
action('Código')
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
action('Código')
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
action('Subir nota')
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
action('Abrir (Ctrl+O)')
await tick()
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
byText('Aparência').attrs.onClick()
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
await choose('Notação abaixo da letra no Triplex', 'gregall')
assert(layerY() > 0)
await choose('Exibição de NABC', 'hidden')
assert(!byClass('nabc'))
await choose('Exibição de NABC', 'auto')
assert(layerY() < 0)
assert.equal(field().attrs.value, beforePrint)
const ancient = find((a) => a['data-segment'] === 1 && a['data-layer'] === 0)
assert(ancient)
ancient.attrs.onClick({ preventDefault() {}, stopPropagation() {}, clientX: 180, clientY: 270 })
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
  action('Abrir (Ctrl+O)')
  await tick()
  context(0)
  await tick()
  byText('NABC').attrs.onClick()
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
  action('Abrir (Ctrl+O)')
  await tick()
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
assert(!byClass('ancient'))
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
action('Abrir (Ctrl+O)')
await tick()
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
  context(0)
  await tick()
  byText(label).attrs.onClick()
  await tick()
  assert.deepEqual(commands.at(-1).operation, { type: 'mark', index: 0, sign })
}
context(0)
await tick()
await choose('Altura da voz sobreposta', 'f')
byText('Sobrepor dois').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, { type: 'overlay', index: 0, pitch: 'f' })
context(0)
await tick()
await choose('Tipo de arco', 'ocb')
byText('Inserir arco').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, { type: 'bracket', index: 0, kind: 'ocb', mm: 33 })
context(0)
await tick()
byText('Neuma').attrs.onClick()
await tick()
await choose('Modelo de neuma', 'gwig>.')
byText('Aplicar modelo').attrs.onClick()
await tick()
assert.deepEqual(commands.at(-1).operation, { type: 'pattern', index: 0, template: 'gwig>.' })
// Atalhos e o teclado sequencial chegam à mesma operação Rust da paleta.
action('Entrada sequencial por teclado')
await tick()
await key('h')
await tick()
assert.equal(commands.at(-1).slot.shape, 'punctum')
assert.equal(commands.at(-1).slot.position, 'h')
await key('Escape')
action('Título e dados')
await tick()
const titleForm = () => find((a) => a['aria-label'] === 'Metadados GABC')
assert(titleForm())
byText('Cancelar').attrs.onClick()
await tick()
assert(!find((a) => a['aria-label'] === 'Metadados GABC'))
context(0)
await tick()
byText('Sílaba').attrs.onClick()
await tick()
byText('Tradução e área sem quebra').attrs.onClick()
await tick()
assert(find((a) => a['aria-label'] === 'Anotações GABC'))
byText('Cancelar').attrs.onClick()
await tick()
// Busca por regex usa a seleção real da área de código.
await key('f', { ctrlKey: true })
const regexSearch = find((a) => a['aria-label'] === 'Localizar texto')
action('Expressão regular')
regexSearch.attrs.onInput({ target: { value: 'g|h' } })
await tick()
assert(/^[gh]$/.test(selection()))
await key('Escape')
// As setas passam pela barra interna, e a nota nova pode entrar dos dois lados dela.
opened = barred
source = readFileSync(barredPath, 'utf8')
action('Abrir (Ctrl+O)')
await tick()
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
action('Abrir (Ctrl+O)')
await tick()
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
  action('Abrir (Ctrl+O)')
  await tick()
}
await key('Escape')
// Ctrl+Enter põe a quebra depois da barra que segue a sílaba e desfaz a que já existe.
async function openLines() {
  opened = lines
  source = readFileSync(brokenPath, 'utf8')
  action('Abrir (Ctrl+O)')
  await tick()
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
assert(!find((a) => a['data-erase']))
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
fresh.unmount()

console.log('Também verificados: teclado sequencial, metadados, anotações e busca regex.')
console.log(
  'Arrasto, prévia, cancelamento, áudio e seleção de ' +
    notes.length +
    ' notas em três níveis de zoom verificados. Paleta, menu, passagens, letra, seleção GABC, diagnósticos, busca, impressão e camadas NABC verificados.',
)
