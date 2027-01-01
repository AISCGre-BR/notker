// Confere o texto do relato e o endereço que abre o programa de e-mail.
import assert from 'node:assert/strict'
import { build } from 'vite'

const dir = 'target/feedback'
await build({
  logLevel: 'error',
  build: {
    outDir: dir,
    lib: { entry: 'ui/feedback.ts', formats: ['es'], fileName: () => 'feedback.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
const { mailLink, reportText } = await import('../target/feedback/feedback.mjs')
const report = { kind: 'problem', text: ' Não toca & trava ' }
assert.equal(reportText(report), 'Não toca & trava')
const project = reportText({ ...report, project: '{"src":"data:image/png;base64,AAAA+/9=","n":1}' })
assert.match(project, /--- Projeto ---\n\{"src":"data:\(imagem omitida\)","n":1\}$/)
const full = reportText({ ...report, details: 'Notker 0.2.0', gabc: '%%\n(c4) A(g)\n' })
assert(full.includes('Notker 0.2.0') && full.endsWith('(c4) A(g)'))

const short = mailLink('a@example.org', 'problem', full)
const url = new URL(short.url)
assert(!short.paste)
assert.equal(url.pathname, 'a@example.org')
assert.equal(url.searchParams.get('subject'), 'Notker: problema')
assert.equal(url.searchParams.get('body'), full.replaceAll('\n', '\r\n'))
const long = mailLink('a@example.org', 'suggestion', 'ã'.repeat(1000))
assert(long.paste && long.url.length < 1900 && !long.url.includes('%C3%A3%C3%A3'))
console.log('Relato, endereço de e-mail e relato longo conferidos.')
