import assert from 'node:assert/strict'
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { execFileSync } from 'node:child_process'
import { prepare } from './print-render.mjs'

const dir = 'target/test-nabc'
const example = 'examples/edicao-07-nabc.gabc'
const {
  scores: [score],
  defaults,
  nabcCatalog,
  nabcIssues,
  tradition,
  shapeNabc,
  moveUnit,
  changeAddition,
  replaceUnit,
  character,
  layout,
  latexSource,
  paginate,
  printDefaults,
  render,
  vectorPdf,
  run: capture,
} = await prepare(dir, [example])
const tables = JSON.parse(readFileSync('render/data/nabc-metrics.json', 'utf8'))
for (const [font, table] of Object.entries(tables)) {
  const { neumes, letters } = nabcCatalog(font)
  assert.equal(neumes.length, font === 'gregall' ? 490 : 495)
  for (const code of neumes) {
    const run = shapeNabc(code, font, 32)
    assert.deepEqual(run.unsupported, [], code)
    assert.deepEqual(
      run.signs.map((s) => s.char.codePointAt(0)),
      [table[code][0]],
      code,
    )
    assert(run.left < run.right && run.top < run.bottom)
  }
  for (const letter of letters) {
    for (const pos of [1, 2, 3, 4, 6, 7, 8, 9]) {
      const field = 'vi' + letter + pos
      assert.deepEqual(shapeNabc(field, font, 20).unsupported, [], field)
    }
  }
  console.log(font, neumes.length, 'neumas e', letters.length, 'letras em oito posições externas')
}
for (const [font, code, equivalent] of [
  ['grelaon', 'trsun1lsa5lsa3', 'trsun1lsa3lsa5'],
  ['gregall', 'cl!pilst3lsc1', 'cl!pilsc1lst3'],
  ['gregall', 'tohg!ciGhi', 'to!ciGhh'],
  ['grelaon', 'tohg!pohe', 'to!pohd'],
]) {
  assert.deepEqual(
    shapeNabc(code, font, 32).signs.map((s) => s.char),
    [character(font, equivalent)],
    code,
  )
}
assert.deepEqual(shapeNabc('pp2/su1', 'gregall', 24).unsupported, ['pp2', 'su1'])
for (const font of ['gregall', 'grelaon']) {
  const { puncta } = nabcCatalog(font)
  assert.equal(puncta.length, font === 'gregall' ? 68 : 40)
  for (const key of puncta) {
    assert(character(font, key))
    assert.deepEqual(shapeNabc('vi' + key, font, 20).unsupported, [], key)
  }
}
// Um arrasto é local, inclusive quando a ligadura tem duas alturas diferentes.
const original = 'vi/tohg!ciGhilsl1lst3/ta'
const before = shapeNabc(original, 'gregall', 100)
assert.deepEqual(before.unsupported, [])
const compound = before.units[1]
assert.equal(compound.code, 'tohg!ciGhilsl1lst3')
assert.equal(moveUnit(original, compound, 1, 7), undefined)
assert.equal(moveUnit(original, compound, 1, -7), undefined)
const moved = moveUnit(original, compound, 1, 1)
assert.equal(moved, 'vi//tohh!ciGhjlsl1lst3ta')
const after = shapeNabc(moved, 'gregall', 100)
assert.equal(moveUnit(moved, after.units[1], -1, -1), original)
assert.equal(after.center, before.center)
assert.equal(after.bodyCenter, before.bodyCenter)
assert.equal(after.units.length, 3)
assert.equal(after.signs.length, before.signs.length)
for (const [i, s] of before.signs.entries()) {
  const other = after.signs[i]
  assert.equal(other.char, s.char)
  assert(Math.abs(other.x - s.x - (s.unit === 1 ? 26 : 0)) < 1e-6)
  assert(Math.abs(other.y - s.y + (s.unit === 1 ? 14.35 : 0)) < 1e-6)
}
const changed = changeAddition(compound, 0, 'lsl9')
assert.equal(replaceUnit(original, compound, changed), 'vi/tohg!ciGhilsl9lst3/ta')
assert.equal(changeAddition(compound, 1, ''), 'tohg!ciGhilsl1')
const body = shapeNabc('vi', 'gregall', 100)
const wide = shapeNabc('vilspar4', 'gregall', 100)
const main = wide.signs.find((s) => s.char === body.signs[0].char)
assert(main.x > 0)
assert(Math.abs(main.x - wide.bodyCenter + body.center) < 1e-6)
assert(wide.center < wide.bodyCenter)
assert.deepEqual(nabcIssues(score, defaults), [])
// O 1º campo automático segue os códigos da peça; a escolha manual prevalece.
const guess = (...fields) => {
  const page = { nabc: true, groups: [{ segments: [{ first: 0, count: 1, fields }] }] }
  return ['auto', 'gregall', 'grelaon'].map((firstNabc) =>
    tradition(page, { ...defaults, firstNabc }, 0),
  )
}
assert.deepEqual(guess('un1hg'), ['grelaon', 'gregall', 'grelaon'])
assert.deepEqual(guess('peS'), ['gregall', 'gregall', 'grelaon'])
assert.deepEqual(guess('vi'), ['gregall', 'gregall', 'grelaon'])
assert.deepEqual(guess('un1hg', 'peS'), ['grelaon', 'gregall', 'grelaon'])
assert.deepEqual(guess('', 'un1hg'), ['gregall', 'gregall', 'grelaon'])
const broken = structuredClone(score)
broken.groups[1].segments[1].fields[1] = 'zz'
assert.deepEqual(nabcIssues(broken, { ...defaults, nabcMode: 'hidden' }), [
  { group: 1, index: 2, segment: 1, layer: 1, codes: ['zz'] },
])

const paper = printDefaults(defaults)
const { pages } = paginate([score], defaults, paper, new Set())
const roots = await Promise.all(pages.map((p) => render(p, defaults)))
const pdf = await vectorPdf(roots, paper.width, paper.height, defaults.musicFont)
writeFileSync(dir + '/notker.pdf', new Uint8Array(await pdf.arrayBuffer()))
const cache = resolve(dir, 'tex-cache')
mkdirSync(cache, { recursive: true })
for (const [layer, font] of ['gregall', 'grelaon'].entries()) {
  const cwd = dir + '/' + font
  mkdirSync(cwd, { recursive: true })
  const style = { ...defaults, nabcMode: 'above', nabcSingle: font }
  const runs = layout(score, style).systems.flatMap((row) => row.columns.flatMap((col) => col.runs))
  assert.equal(runs.length, 10)
  assert.deepEqual(
    runs.map((r) => [r.first, r.source]),
    score.groups.flatMap((g) =>
      g.segments.filter((s) => s.fields[layer]).map((s) => [s.first, s.fields[layer]]),
    ),
  )
  const expected = runs.flatMap((r) => r.run.signs.map((s) => s.char.codePointAt(0)))
  const extracted = capture('python3', [
    '-B',
    'tests/dominus-dixit/glyphs.py',
    dir + '/notker.pdf',
    font,
  ])
  assert.deepEqual(JSON.parse(extracted), expected)
  const run = (cmd, args) =>
    execFileSync(cmd, args, {
      cwd,
      env: { ...process.env, TEXMFCACHE: cache, TEXMFVAR: cache },
      stdio: 'inherit',
    })
  copyFileSync(example, cwd + '/partitura.gabc')
  copyFileSync('tests/dominus-dixit/glyphs.lua', cwd + '/glyphs.lua')
  const begin = '\\begin{document}'
  writeFileSync(
    cwd + '/main.tex',
    latexSource(score, style).replace(
      begin,
      begin + '\\directlua{notker_nabc_family="' + font + '";dofile("glyphs.lua")}',
    ),
  )
  const output = cwd + '/' + font + '.json'
  rmSync(output, { force: true })
  run('gregorio', ['-o', 'partitura.gtex', 'partitura.gabc'])
  const gtex = readFileSync(cwd + '/partitura.gtex', 'utf8')
  assert.deepEqual(
    Array.from(gtex.matchAll(/\\GreNABCNeumes\{(\d+)\}\{([^}]*)\}/g))
      .filter((m) => Number(m[1]) === layer + 1)
      .map((m) => m[2]),
    runs.map((r) => r.source),
  )
  run('lualatex', ['-halt-on-error', '-interaction=batchmode', 'main.tex'])
  assert.deepEqual(JSON.parse(readFileSync(output, 'utf8')), expected)
  console.log(font, expected.length, 'glifos iguais aos do GregorioTeX')
}
