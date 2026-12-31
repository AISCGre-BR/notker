// Exercita o resumo na projeção real do Rust, no Vue e nos dois PDFs.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, copyFileSync, writeFileSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { prepare } from './print-render.mjs'
const dir = 'target/summary'
const source = 'examples/resumo-gabc.gabc'
mkdirSync(dir, { recursive: true })
const cargo = (args) =>
  execFileSync('cargo', [args[0], '--offline', '--locked', '-p', 'notker', ...args.slice(1)], {
    stdio: 'inherit',
  })
cargo(['test', '--test', 'engraving', 'compare_summary', '--', '--ignored'])
cargo(['run', '-q', '--', source, dir + '/reaberto.gabc'])
assert.equal(readFileSync(dir + '/reaberto.gabc', 'utf8'), readFileSync(source, 'utf8'))
const {
  scores: [score],
  defaults,
  layout,
  printDefaults,
  paginate,
  render,
  vectorPdf,
  latexSource,
  patterns,
  attachments,
  formatLyric,
  formats,
  lyricSymbols,
} = await prepare(dir, [source])
const style = { ...defaults, initialLines: '0', rubricColor: '#b22222' }
const paper = { ...printDefaults(style), numbered: false }
const { pages } = paginate([score], style, paper, new Set())
const roots = await Promise.all(pages.map((p) => render(p, style)))
const pdf = await vectorPdf(roots, paper.width, paper.height, style.musicFont)
writeFileSync(dir + '/notker.pdf', new Uint8Array(await pdf.arrayBuffer()))
writeFileSync(dir + '/main.tex', latexSource(score, style))
copyFileSync(source, dir + '/partitura.gabc')
const cache = resolve(dir, 'cache')
mkdirSync(cache, { recursive: true })
const run = (cmd, args) =>
  execFileSync(cmd, args, {
    cwd: dir,
    stdio: ['ignore', 'pipe', 'inherit'],
    encoding: 'utf8',
    env: { ...process.env, TEXMFCACHE: cache, TEXMFVAR: cache },
  })
run('gregorio', ['-o', 'partitura.gtex', 'partitura.gabc'])
const gtex = readFileSync(dir + '/partitura.gtex', 'utf8')
for (const id of [
  'GreFlat',
  'GreNatural',
  'GreSharp',
  'GreCustos',
  'GreCavum',
  'GreAccentus',
  'GreReversedAccentus',
  'GreCirculus',
  'GreSemicirculus',
  'GreReversedSemicirculus',
  'GreOverBrace',
  'GreOverCurlyBrace',
  'GreVarBraceSavePos',
])
  assert(gtex.includes('\\' + id), id)
for (let pass = 0; pass < 3; pass++)
  run('lualatex', ['-halt-on-error', '-interaction=batchmode', '-jobname=gregorio', 'main.tex'])
for (const name of ['notker', 'gregorio']) {
  run('gs', ['-q', '-dBATCH', '-dNOPAUSE', '-dPDFSTOPONERROR', '-sDEVICE=nullpage', name + '.pdf'])
  run('pdftoppm', ['-png', '-r', '120', name + '.pdf', name])
}
const { systems } = layout(score, style)
const cols = systems.flatMap((r) => r.columns)
const glyphs = cols.flatMap((c) => c.glyphs)
const notes = glyphs.filter((g) => g.symbol.kind === 'note')
const overlay = notes.findIndex((g) => g.symbol.overlay)
assert(overlay >= 0)
assert.equal(notes[overlay].x, notes[overlay + 1].x)
assert.notEqual(notes[overlay].y, notes[overlay + 1].y)
assert(notes[overlay].symbol.cavum && notes[overlay + 1].symbol.cavum)
assert.deepEqual(
  systems.flatMap((r) => r.arcs.map((a) => a.kind)),
  ['ob', 'ocb', 'ocba'],
)
assert.deepEqual(
  notes.flatMap((g) => g.symbol.special || []),
  [1, 2, 3, 4, 5],
)
assert(notes.some((g) => g.dots?.length === 2 && g.dots[1] < g.dots[0]))
assert.deepEqual(
  glyphs
    .filter((g) => g.symbol.kind === 'division')
    .slice(1, 10)
    .map((g) => g.symbol.sign),
  [',', '\x60', ';', ':', '::', ';1', ';2', ';3', ';6'],
)
assert.deepEqual(
  glyphs
    .filter((g) => g.symbol.kind === 'clef')
    .map((g) => [g.symbol.key, g.symbol.line, g.symbol.flat]),
  [
    ['f', 4, false],
    ['c', 2, true],
    ['c', 4, false],
  ],
)
assert.equal(
  notes
    .slice(3, 16)
    .map((g) => g.symbol.position)
    .join(''),
  'abcdefghijklm',
)
assert(
  glyphs.some(
    (g) => g.symbol.kind === 'custos' && g.symbol.pitch === 'g' && g.custos !== undefined,
  ),
)
const firstNote = (word) =>
  cols.find((c) => c.lyric === word).glyphs.find((g) => g.symbol.kind === 'note').symbol
assert.equal(firstNote('Be').semitones, firstNote('Na').semitones - 1)
assert.equal(firstNote('Di').semitones, firstNote('Na').semitones + 1)
assert.deepEqual(
  glyphs.flatMap((g) => (g.symbol.kind === 'accidental' ? g.symbol.sign : [])),
  ['x', 'y', '#'],
)
assert.deepEqual(notes.filter((g) => g.symbol.linea).length, 5)
const gabc = readFileSync(source, 'utf8')
assert.equal(patterns.length, 19)
for (const [code] of patterns) assert(gabc.includes('(' + code + ')'), code)
for (const [code] of attachments) assert(gabc.includes(code), code)
for (const key of Object.keys(formats)) {
  const r = formatLyric('abc', 1, 2, key)
  assert.equal(r.value, 'a<' + key + '>b</' + key + '>c')
  assert.equal(formatLyric(r.value, r.start, r.end, key).value, 'abc')
}
const text = cols.map((c) => c.lyric).join(' ')
for (const [key, symbol] of Object.entries(lyricSymbols)) {
  assert(gabc.includes(formatLyric('', 0, 0, key).value))
  assert(text.includes(symbol), symbol)
}
const styles = cols.flatMap((c) => c.formatted ?? [])
for (const k of ['bold', 'italic', 'color', 'underline', 'small']) assert(styles.some((r) => r[k]))
console.log(
  notes.length,
  'notas,',
  systems.length,
  'pautas,',
  patterns.length,
  'modelos. PDFs verificados em',
  dir,
)
