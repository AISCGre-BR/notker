// Índices de projeção e patch IPC: testes isolados, sem WebView.
import assert from 'node:assert/strict'
import { performance } from 'node:perf_hooks'
import { build } from 'vite'

await build({
  logLevel: 'error',
  build: {
    outDir: 'target/performance/spatial',
    lib: { entry: 'tests/spatial-performance.ts', formats: ['es'], fileName: () => 'index.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
const { IntervalIndex, nearestNote, applyPagePatch, lineGap, noteWidth, rowWindow, stepWindow, pan, smoothZoom } =
  await import('../target/performance/spatial/index.mjs')
const frames = Array.from({ length: 30000 }, (_, i) => {
  const row = Math.floor(i / 100)
  const top = row * 50 + ((i * 31) % 40) - 10
  const left = (i % 100) * 5
  return { key: 'element:' + i, box: { top, bottom: top + 18, left, right: left + 8 } }
})
// Sobreposições, intervalos de várias pautas e ordem original não ordenada.
frames.unshift({ key: 'arco', box: { top: -30, bottom: 1200, left: 0, right: 500 } })
frames.reverse()
const index = new IntervalIndex(frames, (f) => [f.box.top, f.box.bottom])
const boxes = Array.from({ length: 200 }, (_, i) => ({
  top: (i * 723) % 14500,
  bottom: ((i * 723) % 14500) + 45,
  left: 50,
  right: 250,
}))
boxes.push({ top: -Infinity, bottom: Infinity, left: -Infinity, right: Infinity })
boxes.push({ top: 0, bottom: 0, left: 0, right: 500 })
const intersect = (list, box) =>
  list.filter(
    ({ box: b }) =>
      b.top <= box.bottom && b.bottom >= box.top && b.left <= box.right && b.right >= box.left,
  )
const linear = (box) => intersect(frames, box)
const indexed = (box) => intersect(index.query(box.top, box.bottom), box)
for (const box of boxes) assert.deepEqual(indexed(box), linear(box))
const measure = (action) => {
  const times = []
  for (let j = 0; j < 11; j++) {
    const start = performance.now()
    for (const box of boxes.slice(0, 200)) action(box)
    if (j >= 2) times.push((performance.now() - start) / 200)
  }
  return +times.sort((a, b) => a - b)[4].toFixed(4)
}
console.log(
  JSON.stringify({
    frames: frames.length,
    localQueries: 200,
    linearMs: measure(linear),
    indexedMs: measure(indexed),
  }),
)

// Mesmo algoritmo original de nota mais próxima, inclusive empates e
// tolerância de zoom. A última pauta pode se sobrepor à anterior.
const systems = Array.from({ length: 1000 }, (_, row) => ({
  y: row * lineGap * 7,
  stretch: 0.5 + (row % 4) / 4,
  columns: Array.from({ length: 30 }, (_, col) => ({
    index: row * 30 + col,
    x: col * noteWidth * 1.6,
    glyphs: [
      {
        x: 0,
        y: ((col % 5) * lineGap) / 2,
        stacked: false,
        symbol: { kind: 'note', index: row * 30 + col },
      },
      {
        x: 0,
        y: ((col % 5) * lineGap) / 2,
        stacked: true,
        symbol: { kind: 'note', index: row * 30 + col + 30000 },
      },
    ],
  })),
}))
const sheet = { systems, bottom: lineGap * 3 }
function reference(x, y, scale) {
  let best,
    distance = Infinity
  const margin = 5 / scale
  for (const row of systems) {
    if (y < row.y - 2 * lineGap - margin || y > row.y + sheet.bottom + 2 * lineGap + margin)
      continue
    for (const col of row.columns)
      for (const g of col.glyphs) {
        const dx = x - col.x - g.x * row.stretch,
          dy = y - row.y - g.y
        if (
          Math.abs(dx) > Math.max(margin, (noteWidth * row.stretch) / 2) ||
          Math.abs(dy) > Math.max(margin, lineGap / (g.stacked ? 4 : 2))
        )
          continue
        const d = dx * dx + dy * dy
        if (d < distance) {
          distance = d
          best = { group: col.index, note: g.symbol }
        }
      }
  }
  return best
}
for (let i = 0; i < 400; i++) {
  const row = systems[(i * 173) % systems.length],
    col = row.columns[(i * 13) % 30]
  const x = col.x + (((i % 3) - 1) * noteWidth) / 2,
    y = row.y + col.glyphs[0].y + (((i % 5) - 2) * lineGap) / 4
  const scale = [0.25, 1, 2, 4][i % 4]
  assert.deepEqual(nearestNote(sheet, x, y, scale), reference(x, y, scale))
}
// A busca não relê a lista de todas as pautas a cada evento.
let reads = 0
const watched = {
  ...sheet,
  systems: new Proxy(systems, {
    get(target, key, receiver) {
      if (typeof key === 'string' && /^\d+$/.test(key)) reads++
      return Reflect.get(target, key, receiver)
    },
  }),
}
nearestNote(watched, 0, 0, 1)
reads = 0
for (let i = 0; i < 100; i++) nearestNote(watched, 0, systems[i * 9].y, 1)
assert.equal(reads, 0)

// Patch só se aplica à revisão exata, sem modificar objetos da anterior.
const pages = [
  { title: 'A', groups: [{ lyric: 'a' }, { lyric: 'b' }] },
  { title: 'B', groups: [{ lyric: 'c' }] },
]
const patch = {
  baseRevision: 8,
  piece: 1,
  start: 0,
  remove: 1,
  groups: [{ lyric: 'd' }, { lyric: 'e' }],
}
const next = applyPagePatch(pages, 8, patch)
assert.deepEqual(next[1].groups, patch.groups)
assert.equal(next[0], pages[0])
assert.equal(pages[1].groups[0].lyric, 'c')
for (const invalid of [
  { ...patch, baseRevision: 9 },
  { ...patch, piece: 3 },
  { ...patch, start: -1 },
  { ...patch, remove: 9 },
])
  assert.equal(applyPagePatch(pages, 8, invalid), undefined)
console.log(
  'Índice espacial, prioridade e limites de zoom, revisão IPC e preservação de grupos conferidos.',
)

// Uma vista de navegação deve incluir toda pauta que cruza a tela, mesmo
// com alturas variáveis de Triplex e saltos sem passar pelos intermediários.
const tallRows = systems.map((row, i) => ({ ...row, ascent: 100 + i % 7 * 75,
  lyricY: 350 + i % 5 * 40, below: i % 6 * 30 }))
let prior
for (let i = 0; i < 500; i++) {
  const top = (i * 7919) % (tallRows.at(-1).y + 1000) - 600
  const bottom = top + [400, 1200, 3000, 7000][i % 4]
  const range = rowWindow(tallRows, { top, bottom }, prior)
  for (const [r, row] of tallRows.entries()) {
    if (row.y - row.ascent <= bottom && row.y + row.lyricY + row.below >= top)
      assert(r >= range.first && r < range.end, 'pauta cortada pela janela')
  }
  prior = range
}
// Rolando devagar, entra no máximo uma pauta de cada lado por quadro, o que está
// à vista nunca falta e o montado não cresce sem limite.
{
  let mounted
  for (let top = 0; top < tallRows.at(-1).y; top += 130) {
    const view = { top, bottom: top + 900 }
    for (let frame = 0, settled = false; !settled; frame++) {
      assert(frame < 40, 'janela não estabilizou')
      const step = stepWindow(tallRows, view, mounted)
      if (mounted) assert(step.range.end - mounted.end <= 1 && mounted.first - step.range.first <= 1,
        'várias pautas montadas no mesmo quadro')
      mounted = step.range
      settled = step.settled
      for (const [r, row] of tallRows.entries())
        if (row.y - row.ascent <= view.bottom && row.y + row.lyricY + row.below >= view.top)
          assert(r >= mounted.first && r < mounted.end, 'pauta visível ausente')
    }
    const wanted = rowWindow(tallRows, view)
    assert(mounted.end - mounted.first <= wanted.end - wanted.first + 4, 'janela cresceu demais')
  }
}
// A mão agrupa dezenas de eventos de ponteiro por quadro e aplica a última
// posição mesmo quando o botão é solto antes de requestAnimationFrame.
const scheduled = new Map()
let raf = 0
globalThis.requestAnimationFrame = callback => { scheduled.set(++raf, callback); return raf }
globalThis.cancelAnimationFrame = id => scheduled.delete(id)
const positions = []
const host = Object.assign(new EventTarget(), {
  style: {}, scrollLeft: 1000, scrollTop: 2000,
  setPointerCapture() {},
  scrollTo(x, y) { this.scrollLeft = x; this.scrollTop = y; positions.push([x,y]) },
})
const pointer = (type, x, y, pointerId = 1) => Object.assign(new Event(type), { clientX:x, clientY:y, pointerId })
pan(pointer('pointerdown', 400, 300), host)
for (let i = 1; i <= 120; i++) host.dispatchEvent(pointer('pointermove', 400 - i, 300 - 2*i))
assert.equal(scheduled.size, 1)
assert.equal(positions.length, 0)
const callbacks = [...scheduled.values()]; scheduled.clear()
callbacks.forEach(callback => callback())
assert.deepEqual(positions, [[1120,2240]])
host.dispatchEvent(pointer('pointermove', 250, 0))
host.dispatchEvent(pointer('pointermove', 0, 0, 2))
host.dispatchEvent(pointer('pointerup', 240, -20))
assert.deepEqual(positions, [[1120,2240], [1160,2320]])
assert.equal(scheduled.size, 0)
host.dispatchEvent(pointer('pointermove', 0, 0))
assert.equal(positions.length, 2)
// Registrar ou remover ouvintes durante o arrasto engasga a WebView: um segundo
// arrasto na mesma área não pode fazer nem um nem outro.
const add = host.addEventListener, remove = host.removeEventListener
host.addEventListener = host.removeEventListener = () => assert.fail('a Mão mudou os ouvintes')
pan(pointer('pointerdown', 10, 10), host)
host.dispatchEvent(pointer('pointermove', 20, 20))
host.dispatchEvent(pointer('pointerup', 20, 20))
host.addEventListener = add
host.removeEventListener = remove
scheduled.clear()
console.log('Janela de pautas: 500 vistas com alturas variáveis. Mão: 120 eventos → 1 rolagem por quadro, fim exato.')

// O mesmo tempo físico produz a mesma escala, qualquer que seja a taxa
// de atualização; a convergência inclui quadros sem eventos de entrada.
for (const target of [30, 125, 400]) {
  for (const hz of [60, 120, 144]) {
    let shown = 100
    const dt = 1000 / hz
    const count = Math.floor(50 / dt)
    for (let frame = 0; frame < count; frame++) shown = smoothZoom(shown, target, dt)
    shown = smoothZoom(shown, target, 50 - count * dt)
    assert(Math.abs(shown - smoothZoom(100, target, 50)) < 1e-9)
    let frames = 0
    while (shown !== target && frames++ < hz) {
      const next = smoothZoom(shown, target, dt)
      assert(next >= Math.min(shown, target) && next <= Math.max(shown, target))
      shown = next
    }
    assert.equal(shown, target, 'zoom não convergiu exatamente')
    assert(frames * dt < 200)
  }
}
assert.equal(smoothZoom(100, 100, 16), 100)
assert(Math.abs(smoothZoom(100, 200, 24) * smoothZoom(100, 50, 24) - 10000) < 1e-8)
console.log('Filtro de zoom: convergência exata, sem ultrapassar alvo, invariância temporal em 60/120/144 Hz.')
