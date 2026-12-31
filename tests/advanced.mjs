import assert from 'node:assert/strict'
import { copyFileSync, readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { resolve } from 'node:path'
import { prepare } from './print-render.mjs'
const dir = 'target/test-advanced'
const source = 'examples/edicao-08.gabc'
const api = await prepare(dir, [source, 'examples/edicao-03.gabc'])
const [score, original] = api.scores
const {
  layout,
  defaults,
  paginate,
  printDefaults,
  render,
  vectorPdf,
  latexSource,
  lyricAnnotations,
  replaceAnnotations,
  findGabc,
  replaceGabc,
  gabcCompletions,
  shortcutError,
  shortcutDefaults,
  shortcutChord,
} = api
assert.deepEqual(
  score.groups.flatMap((g) => g.symbols.filter((s) => s.kind === 'note').map((n) => n.position)),
  original.groups.flatMap((g) => g.symbols.filter((s) => s.kind === 'note').map((n) => n.position)),
)
assert.deepEqual(lyricAnnotations('<nlba>Ky<alt>Solo</alt>[Senhor]'), {
  lyric: '<nlba>Ky',
  translation: 'Senhor',
  above: 'Solo',
  translationEnd: false,
})
assert.deepEqual(lyricAnnotations('e</nlba>[/]'), {
  lyric: 'e</nlba>',
  translation: '',
  above: '',
  translationEnd: true,
})
assert.equal(replaceAnnotations('Ký', 'Senhor', 'Solo', false), 'Ký<alt>Solo</alt>[Senhor]')
const styles = { ...defaults, initialLines: '0' }
const sheet = layout(score, styles)
const sys = sheet.systems[0]
const ky = sys.columns.find((c) => c.lyric === 'Ky')
const e = sys.columns.find((c) => c.lyric === 'e')
assert(ky && e)
assert.equal(ky.translation, 'Senhor')
assert.deepEqual(
  ky.above.map((item) => item.text),
  ['Solo'],
)
assert(ky.aboveY < 0 && ky.translationY > sys.lyricY)
assert(Math.abs(ky.translationX - (e.x - ky.x) / (2 * sys.stretch)) < 1e-6)
assert.equal(sys.forced.ragged, true)
assert.equal(sys.forced.custos, false)
const narrow = layout(score, styles, false, { width: 80, margin: 15 })
const firstRow = narrow.systems[0]
assert(
  firstRow.columns.some((c) => c.lyric === 'Ky') && firstRow.columns.some((c) => c.lyric === 'e'),
)
const cols = sheet.systems.flatMap((r) => r.columns)
assert(cols.flatMap((c) => c.glyphs).some((g) => g.symbol.extras?.includes('[cs:t]')))
assert(cols.flatMap((c) => c.glyphs).some((g) => g.symbol.extras?.includes('[cn:vi]')))
assert(cols.flatMap((c) => c.glyphs).some((g) => g.symbol.extras?.includes('[oll:0;2mm]')))
const find = (text, term, regex = false, ignoreCase = false) =>
  findGabc(text, term, regex, ignoreCase).hits
assert.equal(find('Ký kyrie KÝ', 'ký', false, true).length, 2)
assert.equal(find('(g) [g]', '[g]').length, 1)
assert.equal(findGabc('x', '[', true, false).error, 'Expressão regular inválida.')
assert.equal(
  replaceGabc('Ky(g)ri(h)', find('Ky(g)ri(h)', '\\(([a-m])\\)', true), '($1.)', true),
  'Ky(g.)ri(h.)',
)
assert.equal(replaceGabc('abc', find('abc', '(?=b)', true), 'X', true), 'aXbc')
assert.equal(replaceGabc('a a', find('a a', 'a'), '$&', false), '$& $&')
assert(gabcCompletions('na', 2).suggestions.some((s) => s.text === 'name: ;'))
assert(gabcCompletions('%%\nKy(g[cs', 10).suggestions.some((s) => s.text === '[cs:]'))
assert.equal(shortcutError(shortcutDefaults, 'file.metadata', 'Ctrl+S'), 'Este atalho já está em uso.')
assert.equal(
  shortcutChord({ key: 'T', ctrlKey: true, metaKey: false, altKey: true, shiftKey: true }),
  'Ctrl+Alt+Shift+T',
)
const paper = printDefaults(styles)
const { pages } = paginate([score], styles, paper, new Set())
const roots = await Promise.all(pages.map((p) => render(p, styles)))
const pdf = await vectorPdf(roots, paper.width, paper.height, styles.musicFont)
writeFileSync(dir + '/notker.pdf', new Uint8Array(await pdf.arrayBuffer()))
writeFileSync(dir + '/main.tex', latexSource(score, styles))
copyFileSync(source, dir + '/partitura.gabc')
const cache = resolve(dir, 'tex-cache')
mkdirSync(cache, { recursive: true })
const run = (cmd, args) =>
  execFileSync(cmd, args, {
    cwd: dir,
    encoding: 'utf8',
    env: { ...process.env, TEXMFCACHE: cache, TEXMFVAR: cache },
    stdio: ['ignore', 'pipe', 'inherit'],
  })
run('gregorio', ['-o', 'partitura.gtex', 'partitura.gabc'])
const gtex = readFileSync(dir + '/partitura.gtex', 'utf8')
for (const token of [
  'GreWriteTranslationWithCenterBeginning',
  'GreTranslationCenterEnd',
  'GreSetTextAboveLines',
  'GreHighChoralSign',
  'GreNABCChar',
  'GreDrawAdditionalLine',
  'GreAdHocSpaceEndOfElement',
])
  assert(gtex.includes(token), token)
for (let i = 0; i < 2; i++)
  run('lualatex', ['-halt-on-error', '-interaction=batchmode', '-jobname=gregorio', 'main.tex'])
for (const name of ['notker', 'gregorio']) {
  run('gs', ['-q', '-dBATCH', '-dNOPAUSE', '-dPDFSTOPONERROR', '-sDEVICE=nullpage', name + '.pdf'])
  run('pdftoppm', ['-png', '-r', '100', name + '.pdf', name])
  const text = run('pdftotext', [name + '.pdf', '-'])
  assert(text.includes('Senhor') && text.includes('Solo'), name)
}
console.log('GABC avançado: projeção, letras, busca, atalhos, diagramação e PDF conferidos.')
