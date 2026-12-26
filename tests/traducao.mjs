// Confere a distribuição da tradução inteira, a borracha nos textos e a herança dos estilos.
import assert from 'node:assert/strict'
import { build } from 'vite'
const outDir = 'target/traducao'
await build({
  logLevel: 'error',
  build: {
    outDir,
    lib: {
      entry: { translation: 'ui/translation.ts', eraser: 'ui/eraser.ts', engraving: 'ui/engraving.ts' },
      formats: ['es'],
    },
  },
})
const load = (name) => import(`../${outDir}/${name}.js`)
const { phrases, assign, distribute, translationChanges, withTranslation, written } =
  await load('translation')
const { erasure, readEraseKey } = await load('eraser')
const { completeEngraving, defaults, engravingDiff, parseEngraving } = await load('engraving')

const note = { kind: 'note' }
const bar = (sign) => ({ kind: 'division', sign })
const group = (lyric, joined = false, symbols = [note]) => ({ lyric, joined, symbols, comments: [] })
const groups = [
  group('', false, [{ kind: 'clef' }]),
  group('Ky'), group('ri', true), group('e', true), group('*', false, [bar(',')]),
  group('e<alt>Solo</alt>'), group('lé', true), group('i', true), group('son.', true),
  group('', false, [bar('::')]),
  group('Chri'), group('ste', true), group('e'), group('lé', true), group('i', true), group('son.', true),
  group('<i>ij.</i>', false, [bar('::')]),
]
const list = phrases(groups)
assert.deepEqual(list.map((p) => p.lyric), ['Kyrie eléison.', 'Christe eléison.'])
assert.equal(written(list), '')
const texts = (text) => Object.fromEntries(distribute(text, list))
const lines = 'Senhor, tende piedade\nCristo, tende piedade de nós'
assert.deepEqual(assign(lines, list), lines.split('\n'))
// A ordem e todas as palavras se mantêm, seja qual for o número de linhas.
for (const text of [lines, lines.replace('\n', ' '), 'a\nb\nc\nd\ne', 'um', 'um\n\ndois três', 'x '.repeat(90)]) {
  const parts = [...distribute(text, list)]
  assert.equal(parts.map(([, part]) => part).join(' '), text.trim().split(/\s+/).join(' '))
  assert.deepEqual(parts.map(([at]) => at), parts.map(([at]) => at).toSorted((a, b) => a - b))
}
assert(texts(lines)[1].startsWith('Senhor') && texts(lines)[10].startsWith('Cristo'))
const apply = (changes) =>
  groups.map((g, i) => ({ ...g, ...changes.find((change) => change.group === i) }))
const translated = apply(translationChanges(lines, groups))
assert.equal(written(phrases(translated)), lines)
assert(translated[5].lyric.startsWith('e<alt>Solo</alt>['))
assert.deepEqual(translationChanges(lines, translated), [])
assert.deepEqual(translationChanges('', translated).map((c) => c.lyric), ['Ky', 'e<alt>Solo</alt>', 'Chri', 'e'])
assert.equal(withTranslation('a$[b<v>[x]</v>[velha][/]', 'nova'), 'a$[b<v>[x]</v>[nova]')

const erase = (key, lyric, fields) =>
  erasure(readEraseKey(key), [{ ...group(lyric), segments: [{ fields }] }])
assert.equal(erase('lyric:0', '<b>De<i>o</i><alt>Solo</alt>[Deus]').operation.lyric, '<b><alt>Solo</alt>[Deus]')
assert.equal(erase('above:0', 'De<alt>Solo</alt>[Deus]').operation.lyric, 'De[Deus]')
assert.equal(erase('translation:0', 'De<alt>Solo</alt>[Deus]').operation.lyric, 'De<alt>Solo</alt>')
for (const [unit, left] of [[0, 'ta//pu'], [1, 'vi/pu'], [2, 'vi/ta']])
  assert.equal(erase('nabc:0:0:0:' + unit, '', ['vi/ta//pu']).operation.updates[0].value, left)
assert.deepEqual(erase('subtitle').headers, ['office-part', 'occasion'])

// Estilos antigos: o subtítulo segue o título, e o texto acima segue as rubricas.
const old = parseEngraving({ titleColor: '#112233', rubricColor: '#445566' })
assert.deepEqual([old.subtitleColor, old.aboveColor], ['#112233', '#445566'])
for (const style of [old, { ...old, subtitleColor: defaults.subtitleColor, aboveColor: '#b22222' }, defaults])
  assert.deepEqual(completeEngraving(engravingDiff(style)), { ...style })
// A referência segue o subtítulo, dito ou herdado, e o texto acima segue a fonte da letra.
const partial = parseEngraving({ titleSize: 120, subtitleColor: '#778899', textFont: 'Latin Modern Sans' })
assert.deepEqual(
  [partial.commentarySize, partial.commentaryColor, partial.aboveFont],
  [120, '#778899', 'Latin Modern Sans'],
)
for (const style of [partial, { ...partial, commentaryColor: '#000000', aboveFont: defaults.aboveFont }])
  assert.deepEqual(completeEngraving(engravingDiff(style)), { ...style })
console.log('Tradução inteira, borracha e herança de estilos verificadas.')
