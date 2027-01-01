// Confere a tradução em sílabas, a cor e o tamanho dos textos, a borracha nos textos e a herança dos estilos.
import assert from 'node:assert/strict'
import { build } from 'vite'
const outDir = 'target/traducao'
await build({
  logLevel: 'error',
  build: {
    outDir,
    lib: {
      entry: { lyrics: 'ui/lyrics.ts', translation: 'ui/translation.ts', eraser: 'ui/eraser.ts', engraving: 'ui/engraving.ts', selection: 'ui/selection.ts', textInk: 'ui/textInk.ts', ink: 'ui/ink.ts', initial: 'ui/initial.ts', presets: 'ui/presets.ts', colors: 'ui/colors.ts' },
      formats: ['es'],
    },
  },
})
const load = (name) => import(`../${outDir}/${name}.js`)
const { placeSyllables, slots, translationChanges, withTranslation, written } =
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
// Cada sílaba da tradução fica sob uma sílaba cantada. Asteriscos sob barras não contam.
const list = slots(groups)
assert.deepEqual(list.map((s) => s.group), [1, 2, 3, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15])
assert.equal(written(groups), '')
const under = (text) =>
  Object.fromEntries(placeSyllables(text, list).placed.filter((p) => p.text).map((p) => [p.group, p.text]))
const lines = 'Se-nhor, ten-de~pi-e-da-de\nCris-to, ten-de _ pi'
assert.deepEqual(under(lines), {
  1: 'Se-', 2: 'nhor,', 3: 'ten-', 5: 'de pi-', 6: 'e-', 7: 'da-', 8: 'de',
  10: 'Cris-', 11: 'to,', 12: 'ten-', 13: 'de', 15: 'pi',
})
// Uma frase que passou do fim continua, e a linha seguinte não apaga nada. O que sobra é contado.
assert.deepEqual(Object.keys(under('a b c d e f g h\ni')).map(Number), [1, 2, 3, 5, 6, 7, 8, 10, 11])
assert.equal(placeSyllables('x '.repeat(20), list).excess, 7)
assert.deepEqual(under('\nCris'), { 10: 'Cris' })
const caret = placeSyllables(lines, list).placed.find((p) => p.group === 10)
assert.equal(lines.slice(caret.start, caret.end), 'Cris-')
const apply = (changes, from = groups) =>
  from.map((g, i) => ({ ...g, ...changes.find((change) => change.group === i) }))
const translated = apply(translationChanges(lines, groups))
assert.equal(translated[1].lyric, 'Ky[Se-]')
assert.equal(translated[5].lyric, 'e<alt>Solo</alt>[de pi-]')
assert.equal(written(translated), lines)
assert.deepEqual(translationChanges(lines, translated), [])
assert.deepEqual(written(apply(translationChanges('', translated), translated)), '')
assert.equal(withTranslation('a$[b<v>[x]</v>[velha][/]', 'nova'), 'a$[b<v>[x]</v>[nova]')
// Uma tradução centralizada em várias sílabas só perde o fim quando muda.
const long = [...groups]
long[1] = group('Ky[Senhor, piedade]')
long[3] = group('e[/]', true)
assert.equal(written(long), 'Senhor,~piedade')
assert.deepEqual(translationChanges(written(long), long), [])
assert.deepEqual(translationChanges('Se-nhor', long).map((c) => c.lyric), ['Ky[Se-]', 'ri[nhor]', 'e'])

// Um valor digitado vai além do controle deslizante, até um limite largo. Os presets são válidos.
assert.equal(parseEngraving({ initialSize: 300 }).initialSize, 300)
assert.equal(parseEngraving({ initialSize: 401 }).initialSize, 100)
const { builtins } = await load('presets')
for (const { name, style } of builtins)
  assert.deepEqual(engravingDiff(parseEngraving(style)), engravingDiff(completeEngraving(style)), name)
// Trocar a letra da capitular conserva as marcas e as anotações da sílaba.
const { initialLetter, withInitialLetter } = await load('initial')
assert.equal(initialLetter('<b>Ky</b><alt>Solo</alt>[Se-]'), 'K')
assert.equal(withInitialLetter('<b>Ky</b><alt>Solo</alt>[Se-]', 'C'), '<b>Cy</b><alt>Solo</alt>[Se-]')
assert.equal(initialLetter("<sp>'ae</sp>ter"), undefined)

// Cor e tamanho: vão e voltam no GABC, e a letra escrita de novo os conserva.
const { inkOf, inkOperations, bareLyric, withLyric } = await load('textInk')
const { readInk, withInk } = await load('ink')
const pink = { color: '#ec008c', points: 12 }
const tex = '\\color{rgb,255:red,236;green,0;blue,140}\\fontsize{12}{14.4}\\selectfont '
assert.equal(withInk('Schola', pink, false), tex + 'Schola')
assert.deepEqual(readInk('<v>' + tex + '</v>Ky'), pink)
assert.equal(withInk(withInk('Ky', pink, true), {}, true), 'Ky')
assert.deepEqual(readInk('<v>\\textbf{a}</v>Ky'), {})
const three = [{ ...group('Ky<alt>Solo</alt>[Se-]'), symbols: [{ kind: 'note', index: 0, extras: ['[alt:Todos]'] }] }]
const all = ['lyric:0', 'above:0', 'translation:0', 'aboveNote:0']
const painted = inkOperations(all, pink, three)
assert.deepEqual(painted, [
  { type: 'noteExtra', index: 0, kind: 'above', value: '[alt:' + tex + 'Todos]' },
  { type: 'eraseText', group: 0, lyric: `<v>${tex}</v>Ky<alt>${tex}Solo</alt>[<v>${tex}</v>Se-]` },
])
const colored = [{ ...three[0], lyric: painted[1].lyric }]
for (const key of all.slice(0, 3)) assert.deepEqual(inkOf(key, colored), pink)
assert.equal(bareLyric(colored[0].lyric), 'Ky')
assert.equal(withLyric(colored[0].lyric, 'Chri'), colored[0].lyric.replace('Ky', 'Chri'))
assert.equal(withLyric('a[b]c<alt>d</alt>', 'a c'), 'a c<alt>d</alt>[b]')
assert.equal(inkOperations(all, { color: undefined, points: undefined }, colored)[0].lyric, three[0].lyric)
assert.equal(translationChanges('No-', colored)[0].lyric, colored[0].lyric.replace('Se-', 'No-'))
// Duas partes no mesmo texto não se separam com segurança: ficam como o arquivo as traz.
const twice = 'a<alt>b</alt>c<alt>d</alt>'
assert.equal(bareLyric(twice), twice)
assert.deepEqual(inkOperations(['above:0', 'lyric:0'], pink, [group(twice)]), [])
const { readColor, officialColors } = await load('colors')
assert.deepEqual([readColor('EC008C'), readColor(' #fa0 '), readColor('azul')], ['#ec008c', '#ffaa00', undefined])
assert.deepEqual(officialColors.slice(0, 2).map(([c]) => c), ['#ec008c', '#e5352c'])

const erase = (key, lyric, fields) =>
  erasure(readEraseKey(key), [{ ...group(lyric), segments: [{ fields }] }])
assert.equal(erase('lyric:0', '<b>De<i>o</i><alt>Solo</alt>[Deus]').operation.lyric, '<b><alt>Solo</alt>[Deus]')
assert.equal(erase('above:0', 'De<alt>Solo</alt>[Deus]').operation.lyric, 'De[Deus]')
assert.equal(erase('translation:0', 'De<alt>Solo</alt>[Deus]').operation.lyric, 'De<alt>Solo</alt>')
for (const [unit, left] of [[0, 'ta//pu'], [1, 'vi/pu'], [2, 'vi/ta']])
  assert.equal(erase('nabc:0:0:0:' + unit, '', ['vi/ta//pu']).operation.updates[0].value, left)
assert.deepEqual(erase('subtitle').headers, ['office-part', 'occasion'])

// Seleção: um mesmo campo perde os dois neumas, e a letra e o texto acima saem um depois do outro.
const { between, eraseAll } = await load('selection')
const mixed = [
  group('Ky', false, [{ kind: 'note', index: 0 }]),
  { ...group('ri<alt>Solo</alt>', true, [{ kind: 'note', index: 1 }, bar(',')]), segments: [{ fields: ['vi/ta//pu'] }] },
]
const wiped = eraseAll(
  ['lyric:0', 'note:1', 'mora:1', 'nabc:1:0:0:0', 'above:1', 'nabc:1:0:0:2', 'lyric:1', 'control:1:0', 'title'],
  mixed,
)
assert.deepEqual(wiped.notes, [1])
assert.deepEqual(wiped.headers, ['name'])
assert.deepEqual(wiped.operations.map((o) => [o.type, o.group]), [
  ['nabc', 1], ['nabc', 1], ['eraseText', 1], ['eraseText', 1], ['removeSign', 1], ['eraseText', 0],
])
assert.deepEqual(
  [wiped.operations[1].updates[0].value, wiped.operations[3].lyric],
  ['ta', ''],
)
const drawn = ['lyric:0', 'note:0', 'control:1:0', 'note:1', 'lyric:1']
assert.deepEqual(between(drawn, 'lyric:1', 'lyric:0', mixed), ['lyric:0', 'lyric:1'])
assert.deepEqual(between(drawn, 'lyric:1', 'note:1', mixed), ['note:1', 'lyric:1'])
assert.deepEqual(between(drawn, 'title', 'note:1', mixed), ['title', 'note:1'])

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
console.log('Tradução em sílabas, cores, borracha e herança de estilos verificadas.')

// A letra inteira em um texto só.
{
  const { lyricDraft, withChanges, writtenLyrics } = await load('lyrics')
  const text = writtenLyrics(groups)
  assert.equal(text, 'Ky-ri-e e-lé-i-son.\nChri-ste e-lé-i-son.')
  assert.deepEqual(lyricDraft(text, groups), { changes: [], excess: 0, invalid: undefined })
  const edit = (next, from = groups) => {
    const { changes } = lyricDraft(next, from)
    const result = withChanges(from, changes)
    assert.equal(writtenLyrics(result), next)
    return { changes, result }
  }
  // Uma sílaba corrigida muda só ela, e o texto acima e a tradução ficam.
  assert.deepEqual(edit(text.replace('e-lé', 'E-lé')).changes, [{ group: 5, lyric: 'E<alt>Solo</alt>', joined: false }])
  // Tirar o hífen separa a palavra, e a linha de baixo não se move quando a de cima encurta.
  assert.deepEqual(edit(text.replace('Ky-ri', 'Ky ri')).changes, [{ group: 2, lyric: 'ri', joined: false }])
  assert.deepEqual(edit(text.replace('i-son.\n', 'i\n')).changes, [{ group: 8, lyric: '', joined: false }])
  // A formatação acompanha a sílaba que muda de nota e resiste a uma correção.
  const styled = [
    group('<sp>V/</sp>.'), group('<i>ij.</i>'), group('{A}l'), group('le', true), group('', true),
    group('*', true, [bar(',')]), group('a b', true), group('x<v>-</v>y'), group(''),
  ]
  assert.equal(writtenLyrics(styled), '℣. ij. Al-le-_-a~b x‑y')
  assert.deepEqual(lyricDraft(writtenLyrics(styled), styled).changes, [])
  assert.equal(edit('℣. iij. Al-le-_-a~b x‑y', styled).result[1].lyric, '<i>iij.</i>')
  const shifted = edit('No ℣. ij. Al-le-a~b x‑y', styled).result
  assert.deepEqual(shifted.map((g) => g.lyric), ['No', '<sp>V/</sp>.', '<i>ij.</i>', '{A}l', 'le', '*', 'a b', 'x<v>-</v>y', ''])
  assert.equal(edit('℟. ij. Al-le-_-a~b x‑y', styled).result[0].lyric, '<sp>R/</sp>.')
  // A ligadura do GABC não vira espaço no editor de letra inteira.
  const ties = [group('a~o'), group('a<sp>ut</sp>e'), group('e<sp>ot</sp>a'), group('o<sp>dt</sp>a'), group('a<sp>~</sp>o')]
  assert.equal(writtenLyrics(ties), 'a‿o a⌣e e⌢a o⌢⌣a a∼o')
  assert.deepEqual(lyricDraft(writtenLyrics(ties), ties).changes, [])
  assert.equal(edit('á‿o a⌣e e⌢a o⌢⌣a a∼o', ties).result[0].lyric, 'á~o')
  assert.equal(edit('a‿o a⌣e e⌢a á⌢⌣a a∼o', ties).result[3].lyric, 'á<sp>dt</sp>a')
  // Um hífen novo une a palavra por cima da barra.
  const split = [group('Do'), group('', false, [bar(',')]), group('mi')]
  assert.equal(writtenLyrics(split), 'Do mi')
  assert.deepEqual(edit('Do-mi', split).changes.map((c) => [c.group, c.joined]), [[1, true], [2, true]])
  assert.equal(lyricDraft('a b c', split).excess, 1)
  assert.equal(lyricDraft('a(', split).invalid, '(')
}

// Texto fixo nos templates passa pelo tradutor, e toda chave usada existe no catálogo.
{
  const { readdirSync, readFileSync } = await import('node:fs')
  const { parse } = await import('@vue/compiler-dom')
  const catalog = JSON.parse(readFileSync('ui/languages.json', 'utf8'))
  // Nomes próprios, teclas e termos que não se traduzem.
  const names = new Set(['Notker', '· Notker', 'NABC', 'Zoom', 'Triplex', 'Tutorial', 'Ictus', 'Mora',
    'Delete', 'Insert', 'Ctrl+Enter', 'OMR · Beta', 'Português (Brasil)', 'English', 'Italiano', 'Ky-ri-e e-le-i-son'])
  const loose = []
  for (const file of readdirSync('ui').filter((f) => f.endsWith('.vue'))) {
    const source = readFileSync('ui/' + file, 'utf8')
    const template = parse(source, { parseMode: 'sfc' }).children.find((n) => n.tag === 'template')
    const walk = (n) => {
      if (n.type === 1 && n.tag === 'style') return
      const texts = n.type === 2 ? [n.content] : (n.props ?? [])
        .filter((p) => p.type === 6 && ['title', 'aria-label', 'placeholder', 'label', 'alt'].includes(p.name))
        .map((p) => p.value?.content ?? '')
      for (const text of texts)
        if (/\p{L}{3}/u.test(text) && !names.has(text.trim()) && !text.startsWith('@page')) loose.push(`${file}: ${text.trim()}`)
      n.children?.forEach?.(walk)
    }
    if (template) walk(template)
    for (const [, key] of source.matchAll(/\b(?:t|translate|localize)\('((?:[^'\\\n]|\\.)*\p{L}{3}(?:[^'\\\n]|\\.)*)'\)/gu))
      if (!Object.hasOwn(catalog, key.replace(/\\(.)/g, '$1')) && !names.has(key)) loose.push(`${file} (sem catálogo): ${key}`)
  }
  assert.deepEqual(loose, [], 'textos sem tradução')
}
