import assert from 'node:assert/strict'
import { build } from 'esbuild'

const result = await build({
  stdin: {
    resolveDir: process.cwd(),
    contents: `
    export * from './ui/gabcCompletion'
    export * from './ui/gabcContext'
    export * from './ui/i18n'
    export * from './ui/neumeNames'
    export * from './ui/usePlayback'
  `,
  },
  bundle: true,
  write: false,
  platform: 'node',
  format: 'esm',
  external: ['vue'],
  loader: { '.wav': 'dataurl' },
})
globalThis.localStorage = { getItem: () => null, setItem: () => {} }
const {
  language,t,
  gabcCompletions,
  noteTooltip,
  describeNeume,
  neumeCodes,
  matchesNeume,
  setNeumes,
  interpretedNotes,
} = await import(
  'data:text/javascript;base64,' +
    Buffer.from(
      result.outputFiles[0].text.replaceAll(
        'from "vue"',
        'from "' + import.meta.resolve('vue') + '"',
      ),
    ).toString('base64')
)
const start = 'nabc-lines: 2;\n%%\n(c4) A(h|'
const complete = (s, fonts) => gabcCompletions(s, s.length, s.length, fonts).suggestions
for (const [source, font] of [
  [start, 'gregall'],
  [start + 'vi|', 'grelaon'],
  [start + 'vi|un|h|', 'gregall'],
]) {
  const list = complete(source)
  assert(list.length > 0)
  assert(list.every((item) => item.font === font && item.name && item.label === item.text))
}
assert(complete(start, ['grelaon']).every((item) => item.font === 'grelaon'))
assert(complete('(g|').some(item=>item.font))
assert(complete(start + 'torculus').some((item) => item.label === 'to'))
assert(complete(start + 'climacus').some((item) => item.label === 'ci'))
assert(matchesNeume('gregall', 'to', 'tórculus'))
assert(matchesNeume('gregall', 'ci', 'climacs'))
assert(describeNeume('gregall', 'cl>').source.includes('Cardine'))
assert(describeNeume('gregall', 'vilsc2').signs.includes('celeriter'))
assert.equal(describeNeume('gregall', 'cl!po').parts.length, 2)
assert(neumeCodes('grelaon').length > 400)
setNeumes([{ font: 'gregall', code: 'vi/pe', name: 'Primeiro', hidden: false }])
assert(complete(start + 'primeiro').some((item) => item.label === 'vi/pe'))
setNeumes([{ font: 'gregall', code: 'vi/pe', name: 'Primeiro', hidden: true }])
assert(!complete(start + 'primeiro').some((item) => item.label === 'vi/pe'))
assert(complete('%%\n(c4) A(g[').every((item) => !item.font))
for (const key of ['ut', 'ot', 'dt']) {
  const tag = '<sp>' + key + '</sp>'
  assert(complete('%%\n(c4) a<sp').some(item => item.text === tag && item.caret === tag.length))
}
const note = start.indexOf('h|')
assert.equal(noteTooltip(start, note, [[note, note + 1]]), "nota 'h' · lá (clave c4)")
language.value='en'
assert.equal(t('Arquivo'),'File')
assert.equal(t('Projeto'),'Project')
assert.equal(t('Novo projeto…'),'New project…')
assert(noteTooltip(start, note, [[note, note+1]]).includes('clef c4'))
language.value='it'
assert.equal(t('Salvar'),'Salva')
assert.equal(t('Neumas'),'Neumi')
assert.equal(t('Salvar projeto como…'),'Salva progetto come…')
assert(noteTooltip(start, note, [[note, note+1]]).includes('chiave c4'))
language.value='pt-BR'
const timed = interpretedNotes(
  [
    {
      lyric: 'A',
      symbols: [
        { kind: 'note', index: 0, semitones: 0, shape: 'Punctum', horizontal: true },
        { kind: 'division', sign: '::' },
      ],
    },
  ],
  90,
)
assert(timed.get(0).ms > 60000 / 90)
assert(timed.get(0).pauseAfterMs > 0)
console.log('Editor GABC, catálogo e ritmo OK')
