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
