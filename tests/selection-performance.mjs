// Ensaio dos algoritmos de seleção isolados, sem DOM ou WebView.
// Os tempos são descritivos; as asserções verificam ordem e semântica.
import assert from 'node:assert/strict'
import { performance } from 'node:perf_hooks'
import { build } from 'vite'

await build({
  logLevel: 'error',
  build: {
    outDir: 'target/performance/selection',
    lib: { entry: 'ui/selection.ts', formats: ['es'], fileName: () => 'selection.mjs' },
  },
})
const { between, withoutAttached } = await import('../target/performance/selection/selection.mjs')
function measure(action, expected) {
  action()
  const times = []
  for (let i = 0; i < 9; i++) {
    const begin = performance.now()
    const result = action()
    times.push(performance.now() - begin)
    assert.deepEqual(result, expected)
  }
  times.sort((a, b) => a - b)
  return { median: +times[4].toFixed(2), max: +times.at(-1).toFixed(2) }
}
for (const count of [1200, 6000]) {
  const groups = Array.from({ length: count }, (_, index) => ({
    lyric: 'A',
    symbols: [{ kind: 'note', index }],
  }))
  const notes = groups.map((_, index) => 'note:' + index)
  const marks = groups.flatMap((_, i) =>
    ['mora:', 'horizontal:', 'vertical:', 'special:'].map((k) => k + i),
  )
  const lyrics = groups.map((_, index) => 'lyric:' + index)
  const drawn = groups.flatMap((_, i) => [notes[i], lyrics[i]])
  // Uma seleção extensa que contém sinais e suas respectivas notas.
  const attached = measure(() => withoutAttached([...notes, ...marks]), notes)
  // Shift+clique entre tipos diferentes, selecionando somente o intervalo.
  const first = Math.floor(count / 4),
    last = Math.floor((count * 3) / 4)
  const interval = measure(
    () => between(drawn, lyrics[first], notes[last], groups),
    drawn.slice(first * 2, (last + 1) * 2),
  )
  console.log(
    JSON.stringify({
      notes: count,
      keys: notes.length + marks.length,
      attachedMs: attached,
      mixedIntervalMs: interval,
    }),
  )
}
assert.deepEqual(withoutAttached(['mora:1', 'note:2', 'vertical:2', 'lyric:1', 'mora:1']), [
  'mora:1',
  'note:2',
  'lyric:1',
  'mora:1',
])
assert.deepEqual(withoutAttached(['mora:1', 'note:2', 'vertical:2', 'lyric:1'], true), [
  'note:2',
  'lyric:1',
])
const groups = [
  { symbols: [{ kind: 'note', index: 4 }] },
  { symbols: [{ kind: 'note', index: 7 }] },
]
const keys = [
  'title',
  'note:4',
  'lyric:0',
  'nabc:0:0:0:0',
  'nabc:0:0:1:0',
  'note:7',
  'lyric:1',
  'nabc:1:0:0:0',
]
assert.deepEqual(between(keys, 'lyric:1', 'note:4', groups), [
  'note:4',
  'lyric:0',
  'note:7',
  'lyric:1',
])
assert.deepEqual(between(keys, 'nabc:0:0:0:0', 'nabc:1:0:0:0', groups), [
  'nabc:0:0:0:0',
  'nabc:1:0:0:0',
])
assert.deepEqual(between(keys, 'title', 'note:7', groups), ['title', 'note:7'])
assert.deepEqual(between(keys, 'lyric:0', 'note:99', groups), ['lyric:0', 'note:99'])
// Critério estrutural independente da velocidade: nenhum algoritmo precisa
// reler toda a lista de chaves/grupos para cada nota.
let reads = 0
const watchReads = (list) =>
  new Proxy(list, {
    get(target, key, receiver) {
      if (typeof key === 'string' && /^\d+$/.test(key)) reads++
      return Reflect.get(target, key, receiver)
    },
  })
const small = Array.from({ length: 180 }, (_, index) => ({ symbols: [{ kind: 'note', index }] }))
const many = small.flatMap((_, i) => ['note:' + i, 'mora:' + i])
assert.equal(withoutAttached(watchReads(many)).length, small.length)
assert(reads <= many.length * 3, 'busca repetida nas chaves de seleção')
reads = 0
const mixed = small.flatMap((_, i) => ['note:' + i, 'lyric:' + i])
assert.deepEqual(between(mixed, 'lyric:0', 'note:179', watchReads(small)), mixed)
assert(reads <= small.length * 2, 'busca repetida dos grupos das notas')
