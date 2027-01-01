// Registro de erros do relato: operação, limite, repetição e pasta pessoal.
import assert from 'node:assert/strict'
import { build } from 'vite'
const outDir = 'target/erros'
await build({ logLevel: 'error', build: { outDir, lib: { entry: 'ui/errors.ts', formats: ['es'], fileName: () => 'errors.mjs' } } })
const store = new Map()
globalThis.localStorage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) }
const { recordError, errorReport, failedAction, redact } = await import(`../${outDir}/errors.mjs`)

assert.equal(redact('/home/maria/a.gabc e C:\\Users\\Joao Silva'), '~/a.gabc e ~ Silva')
for (let i = 0; i < 15; i++) recordError('edit_note', 'falha ' + i)
recordError('save_score', 'sem permissão em /home/maria/x')
recordError('save_score', 'sem permissão em /home/maria/x')
const lines = errorReport().split('\n')
assert.equal(lines.length, 10)
assert.match(lines.at(-1), /\[save_score\] sem permissão em ~\/x$/)
assert.equal(failedAction('sem permissão em /home/maria/x'), 'Salvar')
assert.equal(failedAction('outra coisa'), undefined)
console.log('Registro de erros confere.')

// Numa sessão gravada, registrar o tempo não pode ser ele mesmo medido.
await build({ logLevel: 'error', build: { outDir: outDir + '/timing', lib: { entry: 'ui/timing.ts', formats: ['es'], fileName: () => 'timing.mjs' } } })
globalThis.window = { __TAURI_INTERNALS__: { invoke: async () => true } }
globalThis.requestAnimationFrame = (frame) => setTimeout(frame)
const { invoke, onTiming } = await import(`../${outDir}/timing/timing.mjs`)
const timed = []
onTiming((command) => {
  timed.push(command)
  if (timed.length < 5) void invoke('session_log', { line: command })
})
await invoke('edit_note')
await new Promise((done) => setTimeout(done, 50))
assert.deepEqual(timed, ['edit_note'])
console.log('Tempos não medem o próprio registro.')
