// Benchmark da camada Vue/SVG sem WebView: projeção Rust de exercícios
// originais, canvas e DOM simulados. Não mede pintura, GPU ou IPC nativo.
// npm run test:performance (tempos descritivos, sem limite de ms dependente da máquina).
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { mkdirSync, writeFileSync } from 'node:fs'
import { performance } from 'node:perf_hooks'
import { build } from 'vite'
import { createRenderer, h, markRaw, nextTick, shallowRef, ref } from 'vue'

const dir = 'target/performance'
mkdirSync(dir, { recursive: true })
const cases = [
  ['curta', 24, false],
  ['longa', 600, false],
  ['triplex', 600, true],
]
const paths = cases.map(([name, count, triplex]) => {
  const path = dir + '/' + name + '.gabc'
  const word = triplex ? 'A(gh|pe|pe) la(ih|cl|cl) ' : 'A(gh) la(ih) '
  writeFileSync(
    path,
    'name: Exercício original;\n' +
      (triplex ? 'nabc-lines: 2;\n' : '') +
      '%%\n(c4) ' +
      word.repeat(count / 2) +
      '(::)\n',
  )
  return path
})
const startProjection = performance.now()
const { stdout } = await promisify(execFile)(
  'cargo',
  [
    'run',
    '-q',
    '--release',
    '--locked',
    '--offline',
    '-p',
    'notker-desktop',
    '--example',
    'visual',
    '--',
    ...paths,
  ],
  { encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 },
)
const pages = stdout.trim().split('\n').map(JSON.parse)
console.log(
  'Projeções Rust (inclui cargo/início do processo):',
  Math.round(performance.now() - startProjection),
  'ms',
)
await build({
  logLevel: 'error',
  build: {
    outDir: dir + '/bundle',
    lib: { entry: 'ui/Sheet.vue', formats: ['es'], fileName: () => 'sheet.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
globalThis.window = new EventTarget()
globalThis.document = {
  createElement: () => ({
    getContext: () => ({ measureText: (text) => ({ width: text.length * 500 }) }),
  }),
}
globalThis.DOMPoint = class {
  constructor(x, y) {
    this.x = x
    this.y = y
  }
  matrixTransform() {
    return this
  }
}
let changedRows
let viewportMock
function node(type, text) {
  return markRaw({
    type,
    text,
    attrs: {},
    children: [],
    style: {},
    closest: (selector) => selector === '.workspace' ? viewportMock?.host ?? null
      : selector === '.sheet-frame' ? viewportMock?.frame ?? null : null,
    getScreenCTM: () => viewportMock?.matrix() ?? ({ a: 1, d: 1, inverse: () => ({}) }),
    setPointerCapture(id) { this.pointer = id },
    hasPointerCapture(id) { return this.pointer === id },
    releasePointerCapture() { this.pointer = undefined },
    setAttribute(name, value) {
      this.attrs[name] = value
    },
    getAttribute(name) {
      return this.attrs[name] ?? null
    },
  })
}
const renderer = createRenderer({
  createElement: (tag) => node(tag),
  createText: (text) => node('#text', text),
  createComment: (text) => node('#comment', text),
  setText(n, text) {
    n.text = text
  },
  setElementText(n, text) {
    n.text = text
  },
  parentNode: (n) => n.parent,
  nextSibling: (n) => n.parent?.children[n.parent.children.indexOf(n) + 1],
  insert(n, parent, anchor) {
    if (n.parent) n.parent.children.splice(n.parent.children.indexOf(n), 1)
    n.parent = parent
    parent.children.splice(anchor ? parent.children.indexOf(anchor) : parent.children.length, 0, n)
  },
  remove(n) {
    n.parent.children.splice(n.parent.children.indexOf(n), 1)
  },
  patchProp(n, key, old, value) {
    n.attrs[key] = value
    if (changedRows) {
      for (let parent = n; parent; parent = parent.parent) {
        if (parent.attrs['data-box']?.startsWith('Sistema ')) {
          changedRows.add(parent)
          break
        }
      }
    }
  },
  insertStaticContent(text, parent, anchor) {
    const n = node('#static', text)
    n.parent = parent
    parent.children.splice(anchor ? parent.children.indexOf(anchor) : parent.children.length, 0, n)
    return [n, n]
  },
})
const { default: Sheet } = await import('../target/performance/bundle/sheet.mjs')
function all(n, predicate, result = []) {
  if (predicate(n)) result.push(n)
  for (const child of n.children) all(child, predicate, result)
  return result
}
function coordinates(note) {
  const glyph = note.parent,
    col = glyph.parent,
    row = col.parent
  const parse = (n) => n.attrs.transform.match(/-?[\d.]+/g).map(Number)
  const [x, y] = parse(glyph),
    [left, , stretch] = parse(col),
    [, top] = parse(row)
  return { clientX: left + x * stretch, clientY: top + y }
}
function distribution(values) {
  const sorted = [...values].sort((a, b) => a - b)
  return {
    median: +sorted[Math.floor(sorted.length / 2)].toFixed(2),
    p95: +sorted[Math.ceil(sorted.length * 0.95) - 1].toFixed(2),
  }
}
const previewStep = async () => {
  throw Error('sem arrasto neste ensaio')
}
for (const [i, score] of pages.entries()) {
  const revision = shallowRef(score)
  let pickedBar
  const selected = ref(0),
    range = shallowRef(),
    matches = shallowRef(),
    elements = shallowRef([])
  const exportFont = ref(undefined),
    zoom = ref(100),
    viewing = ref(false),
    navigationSurface = ref(false)
  const root = node('root')
  const app = renderer.createApp({
    setup: () => () =>
      h(Sheet, {
        score: revision.value,
        selected: selected.value,
        range: range.value,
        matches: matches.value,
        elements: elements.value,
        zoom: zoom.value,
        viewing: viewing.value,
        navigationSurface: navigationSurface.value,
        inspect: false,
        exportFont: exportFont.value,
        previewStep,
        onBar: hit => { pickedBar = hit },
      }),
  })
  const mount = performance.now()
  app.mount(root)
  await nextTick()
  const mountMs = performance.now() - mount
  const svg = all(root, (n) => n.type === 'svg')[0]
  const notes = all(svg, (n) => n.attrs['data-note'] !== undefined)
  const rows = all(svg, (n) => n.attrs['data-box']?.startsWith('Sistema '))
  const samples = [
    ...new Set(Array.from({ length: 45 }, (_, n) => Math.floor((n * (notes.length - 1)) / 44))),
  ]
  const hover = [],
    select = []
  const points = notes.map(coordinates)
  const pointer = (index) => svg.attrs.onPointermove({ target: svg, ...points[index] })
  function hasClass(n, name) {
    return n.attrs.class?.split(' ').includes(name)
  }
  // Aquecimento, e conferência de que o destaque antigo é limpo em outra pauta.
  for (const index of samples.slice(0, 6)) {
    pointer(index)
    await nextTick()
  }
  for (const index of samples) {
    const before = performance.now()
    pointer(index)
    await nextTick()
    hover.push(performance.now() - before)
    assert(hasClass(notes[index], 'pointed'), 'hover da nota ' + index)
    assert.equal(notes.filter((n) => hasClass(n, 'pointed')).length, 1)
  }
  for (const index of [...samples].reverse()) {
    const before = performance.now()
    selected.value = index
    await nextTick()
    select.push(performance.now() - before)
    assert(hasClass(notes[index], 'selected'))
    assert.equal(notes.filter((n) => hasClass(n, 'selected')).length, 1)
  }
  range.value = { first: 1, last: notes.length - 2 }
  await nextTick()
  assert.equal(notes.filter((n) => hasClass(n, 'ranged')).length, notes.length - 2)
  range.value = undefined
  matches.value = new Set([0, notes.length - 1])
  elements.value = ['note:1', 'note:' + (notes.length - 2)]
  await nextTick()
  assert.equal(notes.filter((n) => hasClass(n, 'source-match')).length, 2)
  assert.equal(notes.filter((n) => hasClass(n, 'ranged')).length, 2)
  // A atualização local não deve tocar as outras pautas. Além da latência
  // (dependente da máquina), esta é uma regressão estrutural do renderizador.
  if (rows.length > 2) {
    pointer(0)
    await nextTick()
    changedRows = new Set()
    pointer(notes.length - 1)
    await nextTick()
    assert(changedRows.size <= 2, 'hover atualizou pautas não relacionadas')
    changedRows = new Set()
    selected.value = notes.length - 1
    await nextTick()
    assert(changedRows.size <= 2, 'seleção atualizou pautas não relacionadas')
    changedRows = undefined
  }
  // Os atributos de interação precisam acompanhar a mudança global de modo.
  zoom.value = 125
  await nextTick()
  assert.equal(notes.filter((n) => hasClass(n, 'pointed')).length, 0)
  exportFont.value = 'data:font/ttf;base64,'
  await nextTick()
  assert(notes.every((n) => n.attrs['data-erase'] == null))
  exportFont.value = undefined
  await nextTick()
  assert(notes.every((n) => n.attrs['data-erase'] === 'note:' + n.attrs['data-note']))
  const nodeCount = all(svg, () => true).length
  // Uma revisão do Rust substitui a projeção inteira. A folha tem de
  // atualizar os alvos, a seleção e as posições mesmo usando checkpoints.
  const updated = structuredClone(score)
  const index = Math.floor(notes.length / 2)
  const symbol = updated.groups.flatMap(g => g.symbols).find(s => s.kind === 'note' && s.index === index)
  symbol.position = symbol.position === 'm' ? 'g' : 'm'
  selected.value = index
  await nextTick()
  const edits = []
  const positions = []
  for (let step = 0; step < 12; step++) {
    const edited = step % 2 === 0
    const next = structuredClone(edited ? updated : score)
    changedRows = new Set()
    const editStart = performance.now()
    revision.value = next
    await nextTick()
    if (step >= 2) edits.push(performance.now() - editStart)
    // Uma nota alterada redesenha a própria pauta (e no máximo a vizinha, pelo
    // custos); as deslocadas só mudam de posição.
    assert(changedRows.size <= 2, 'edição local redesenhou ' + changedRows.size + ' pautas')
    changedRows = undefined
    const placed = () => all(svg, (n) => n.attrs['data-box']?.startsWith('Sistema ')).map((n) => n.attrs.transform)
    positions[edited ? 0 : 1] ??= placed()
    assert.deepEqual(placed(), positions[edited ? 0 : 1], 'pautas fora de posição')
    const after = all(svg, n => n.attrs['data-note'] !== undefined)
    assert.equal(after.length, notes.length)
    assert(hasClass(after[index], 'selected'))
    assert(after.every(n => n.attrs['data-erase'] === 'note:' + n.attrs['data-note']))
    if (edited) assert.notDeepEqual(coordinates(after[index]), points[index], 'a posição editada não mudou')
    else assert.deepEqual(after.map(coordinates), points)
  }
  // Uma nova projeção idêntica ainda tem referências diferentes. Não
  // atualize VNodes das pautas cuja geometria e contexto são iguais.
  changedRows = new Set()
  revision.value = structuredClone(score)
  await nextTick()
  const identicalRows = changedRows.size
  changedRows = undefined
  if (rows.length > 2) assert(identicalRows <= 1, 'revisão idêntica atualizou pautas sem mudança')
  const bar = all(svg, n => n.attrs.class?.split(' ').includes('bar-hit')).at(-1)
  assert(bar)
  bar.attrs.onPointerdown({ button: 0, stopPropagation() {} })
  assert(pickedBar, 'callback de barra perdido')
  assert(revision.value.groups[pickedBar.group].symbols.includes(pickedBar.symbol), 'callback de revisão antiga')
  if (cases[i][2]) {
    // Um item NABC reaproveitado deve receber o preview no objeto da
    // projeção atual, não no objeto capturado pelo VNode anterior.
    const group = all(svg, n => n.attrs.class?.split(' ').includes('nabc')).at(-3)
    const sign = all(group, n => n.type === 'text' && n.attrs['data-unit'] !== undefined)[0]
    const event = { target:sign, currentTarget:group, button:0, buttons:1, pointerId:1,
      isPrimary:true, clientX:0, clientY:0 }
    group.attrs.onPointerdown(event)
    svg.attrs.onPointermove({...event,clientX:24})
    await nextTick()
    assert(all(group, n => n.attrs.class?.split(' ').includes('moving')).length,
      'prévia NABC não apareceu após reaproveitar a pauta')
    svg.attrs.onPointerup({...event,clientX:24,button:2})
    await nextTick()
  }
  console.log(
    JSON.stringify({
      case: cases[i][0],
      notes: notes.length,
      rows: rows.length,
      nodes: nodeCount,
      mountMs: +mountMs.toFixed(2),
      hoverMs: distribution(hover),
      selectionMs: distribution(select),
      editMs: distribution(edits),
      identicalRows,
    }),
  )
  if (rows.length > 6) {
    // Viewport simulado com uma altura de janela realista. A geometria
    // continua integral, inclusive a pauta selecionada fora da janela.
    let scrollTop = 0, factor = 0.155
    const host = Object.assign(new EventTarget(), {
      clientTop: 0, clientHeight: 470, getBoundingClientRect: () => ({ top: 0 }),
    })
    svg.closest = (selector) => selector === '.workspace' ? host : null
    svg.getScreenCTM = () => ({ a: factor, d: factor, b: 0, c: 0, f: -scrollTop })
    const frames = new Map()
    let frameId = 0
    globalThis.requestAnimationFrame = callback => { frames.set(++frameId, callback); return frameId }
    globalThis.cancelAnimationFrame = id => frames.delete(id)
    const flush = async () => {
      const callbacks = [...frames.values()]
      frames.clear()
      for (const callback of callbacks) callback()
      await nextTick()
    }
    const presentRows = () => all(svg, n => n.attrs['data-box']?.startsWith('Sistema '))
    const rowPosition = row => Number(row.attrs.transform.match(/translate\(0 ([^)]*)/)[1])
    const checkView = () => {
      const actual = new Set(presentRows().map(r => r.attrs['data-box']))
      for (const row of rows) {
        const y = rowPosition(row) * factor - scrollTop
        if (y >= 0 && y <= host.clientHeight)
          assert(actual.has(row.attrs['data-box']), 'pauta visível ausente: ' + row.attrs['data-box'])
      }
      assert(all(svg, n => n.attrs['data-note'] === index).length === 1, 'pauta selecionada ausente')
    }
    viewing.value = true
    await nextTick()
    await flush()
    checkView()
    const viewingCount = all(svg, () => true).length
    const viewingRows = presentRows().length
    assert(viewingRows < rows.length && viewingCount < nodeCount)
    // Na navegação a folha não registra ouvintes de ponteiro: cada registro
    // custa um recálculo da folha inteira na WebKitGTK.
    assert.equal(all(svg, (n) => Object.keys(n.attrs).some((k) => /^on(Pointer|Lostpointer)/.test(k) && n.attrs[k])).length, 0,
      'folha de navegação com ouvintes de ponteiro')
    let maxRows = viewingRows
    for (const row of [rows.at(-1), rows[4], rows[0], rows.at(-2)]) {
      scrollTop = Math.max(0, rowPosition(row) * factor - 80)
      for (let j = 0; j < 40; j++) host.dispatchEvent(new Event('scroll'))
      assert.equal(frames.size, 1, 'scroll deve agendar só um quadro')
      await flush()
      checkView()
      maxRows = Math.max(maxRows, presentRows().length)
    }
    // Zoom e rolagem rápidos, inclusive salto de volta ao começo.
    factor *= 2
    zoom.value = 250
    await nextTick()
    host.dispatchEvent(new Event('notker-viewport-change'))
    await flush()
    checkView()
    scrollTop = 0
    host.dispatchEvent(new Event('scroll'))
    await flush()
    checkView()
    const zoomedCount = all(svg, () => true).length
    // Exportação deve montar todas as pautas mesmo com modo Mão ativo.
    exportFont.value = 'data:font/ttf;base64,'
    await nextTick()
    assert.equal(presentRows().length, rows.length)
    exportFont.value = undefined
    await nextTick()
    viewing.value = false
    await nextTick()
    assert.equal(presentRows().length, rows.length)
    const restored = all(svg, n => n.attrs['data-note'] !== undefined)
    assert.equal(restored.length, notes.length)
    assert.deepEqual(restored.map(coordinates), points)
    assert(restored.every(n => n.attrs['data-erase'] === 'note:' + n.attrs['data-note']))
    console.log(JSON.stringify({ navigation: cases[i][0], fullRows: rows.length,
      fullNodes: nodeCount, viewingRows, viewingNodes: viewingCount, maxRows,
      zoomedNodes: zoomedCount }))
    // A folha principal usa superfícies SVG de uma pauta durante a
    // navegação. Mesmo ao dividir, a geometria musical e o DOM de edição
    // continuam equivalentes à folha integral.
    const layoutWidth = Number(svg.attrs.viewBox.split(' ')[2])
    viewportMock = { host,
      // Durante o gesto, o getScreenCTM de um SVG pode divergir da
      // transformação CSS; a moldura é a fonte das coordenadas da vista.
      matrix: () => ({ a: 1, d: 1, b: 0, c: 0, f: 0 }),
      frame: { getBoundingClientRect: () => ({ top: -scrollTop, width: layoutWidth * factor }) },
    }
    navigationSurface.value = true
    viewing.value = true
    await nextTick()
    await flush()
    const tileSvgs = () => all(root, n => n.type === 'svg' && n.attrs['data-sheet-tile'])
    const tileRows = () => all(root, n => n.attrs['data-box']?.startsWith('Sistema '))
    const fullHeight = Number(svg.attrs.viewBox.split(' ')[3])
    const checkTiles = () => {
      const surfaces = tileSvgs()
      assert(surfaces.some(n => n.attrs['data-sheet-tile'] === 'header'))
      assert(surfaces.length < rows.length + 1)
      const actual = new Set(tileRows().map(r => r.attrs['data-box']))
      for (const row of rows) {
        const y = rowPosition(row) * factor - scrollTop
        if (y >= 0 && y <= host.clientHeight)
          assert(actual.has(row.attrs['data-box']), 'pauta visível ausente na divisão')
      }
      for (const surface of surfaces) {
        const [, top, width, height] = surface.attrs.viewBox.split(' ').map(Number)
        const pixels = parseFloat(surface.attrs.style.width) / width
        assert(height > 0 && height < fullHeight / 2, 'superfície maior que o esperado')
        assert(Math.abs(parseFloat(surface.attrs.style.height) - pixels * height) < 1e-8)
        assert(Math.abs(parseFloat(surface.attrs.style['--notker-tile-y']) - pixels * top) < 1e-8)
        const row = all(surface, n => n.attrs['data-box']?.startsWith('Sistema '))
        assert.equal(row.length, surface.attrs['data-sheet-tile'] === 'header' ? 0 : 1)
        for (const note of all(surface, n => n.attrs['data-note'] !== undefined))
          assert.deepEqual(coordinates(note), points[note.attrs['data-note']])
      }
      assert.equal(all(root, n => n.attrs['data-note'] === index).length, 1)
      return surfaces
    }
    const initialTiles = checkTiles()
    let retained = 0
    const tallest = Math.max(...initialTiles.map(tile => Number(tile.attrs.viewBox.split(' ')[3])))
    for (const target of [rows[2], rows[3], rows[4], rows.at(-1), rows[0]]) {
      const before = new Map(tileRows().map(r => [r.attrs['data-box'], r]))
      changedRows = new Set()
      scrollTop = Math.max(0, rowPosition(target) * factor - 80)
      host.dispatchEvent(new Event('scroll'))
      await flush()
      checkTiles()
      for (const row of tileRows()) {
        if (!before.has(row.attrs['data-box'])) continue
        assert.equal(row, before.get(row.attrs['data-box']), 'pauta retida foi remontada')
        assert(!changedRows.has(row), 'pauta retida recebeu atualização durante a rolagem')
        retained++
      }
      changedRows = undefined
    }
    assert(retained > 0)
    // Afaste rapidamente no mesmo quadro, sem esperar um novo resize
    // nem alterar o zoom Vue: a janela usa a caixa visual da moldura.
    factor /= 2
    host.dispatchEvent(new Event('notker-viewport-change'))
    await nextTick()
    checkTiles()
    exportFont.value = 'data:font/ttf;base64,'
    await nextTick()
    assert.equal(tileSvgs().length, 0)
    assert.equal(tileRows().length, rows.length)
    exportFont.value = undefined
    viewing.value = false
    await nextTick()
    assert.equal(tileSvgs().length, 0)
    assert.equal(tileRows().length, rows.length)
    const finalNotes = all(root, n => n.attrs['data-note'] !== undefined)
    assert.deepEqual(finalNotes.map(coordinates), points)
    assert(finalNotes.every(n => n.attrs['data-erase'] === 'note:' + n.attrs['data-note']))
    viewportMock = undefined
    const finalSvg = all(root, n => n.type === 'svg')[0]
    finalSvg.attrs.onPointermove({ target: finalSvg, ...points[index] })
    await nextTick()
    assert(hasClass(finalNotes[index], 'pointed'), 'seleção por coordenada não voltou após dividir')
    console.log(JSON.stringify({ tiled: cases[i][0], surfaces: initialTiles.length,
      wholeHeight: fullHeight, maxTileHeight: tallest, retainedWithoutUpdates: retained }))
  }
  app.unmount()
}
