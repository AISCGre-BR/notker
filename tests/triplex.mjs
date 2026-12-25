import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { resolve, delimiter } from 'node:path'
import { prepare } from './print-render.mjs'

const dir = 'target/test-triplex'
const reference = resolve('reference/gregorio/gregorio-6.2.0')
const files = [
  'examples/edicao-09-nabc.gabc',
  reference + '/doc/veni.gabc',
  reference + '/doc/omnes.gabc',
]
const {
  character,
  scores,
  defaults,
  layout,
  latexSource,
  nabcIssues,
  paginate,
  printDefaults,
  render,
  vectorPdf,
  run,
} = await prepare(dir, files)
const cases = [
  ['triplex', 0, { nabcMode: 'triplex', gallAlignment: 'neume' }],
  ['invertido', 0, { nabcMode: 'triplex', nabcTop: 'gregall', gallAlignment: 'neume' }],
  ['veni', 1, {}],
  ['omnes', 2, { firstNabc: 'grelaon' }],
]
const gregorio = process.env.GREGORIO || 'gregorio'
const compare = process.argv.includes('--gregorio')
const cache = resolve(dir, 'tex-cache')
const tex = reference + '/tex'
mkdirSync(cache, { recursive: true })
const env = {
  ...process.env,
  TEXMFCACHE: cache,
  TEXMFVAR: cache,
  TEXINPUTS: tex + delimiter,
  LUAINPUTS: tex + delimiter,
}
if (compare) {
  assert.match(run(gregorio, ['--version']), /Gregorio 6\.2\./)
  // Ambiente de teste misto, opt-in. Não altere a instalação nem as referências.
  if (process.argv.includes('--greciliae-61')) {
    const compat = resolve(dir, 'compat')
    mkdirSync(compat, { recursive: true })
    const lua = readFileSync(tex + '/gregoriotex.lua', 'utf8')
    const check = 'err("\\nUncoherent file versions!'
    assert(lua.includes(check))
    writeFileSync(
      compat + '/gregoriotex.lua',
      lua.replace(
        check,
        'local report = (fontversion:match("6%.1%.0") and gregoriofont.filename:match("greciliae[^/]*%.ttf$")) and warn or err\n      report("\\nUncoherent file versions!',
      ),
    )
    env.LUAINPUTS = compat + delimiter + env.LUAINPUTS
    console.warn('Comparação NABC com GregorioTeX 6.2 e fontes quadradas Greciliae 6.1.')
  }
}

// Separe as duas pautas do estudo pelos intervalos verticais entre as
// caixas de texto. A ordem no fluxo do PDF independe da posição na página.
function checkBands(path, placement) {
  const bands = JSON.parse(
    run('python3', [
      '-c',
      `
import json, subprocess, sys, xml.etree.ElementTree as ET
page, = ET.fromstring(subprocess.check_output(
    ['pdftohtml','-xml','-i','-stdout',sys.argv[1]])).findall('page')
fonts = {f.get('id'): f.get('family').split('+')[-1] for f in page.findall('fontspec')}
rows = sorted((int(t.get('top')), fonts[t.get('font')]) for t in page.findall('text')
              if fonts[t.get('font')] in ('gregall','grelaon'))
bands = []
for y, family in rows:
    if not bands or bands[-1] != family:
        bands.append(family)
print(json.dumps(bands))
`,
      path,
    ]),
  )
  assert.deepEqual(
    bands,
    [placement.above, placement.below, placement.above, placement.below],
    path,
  )
}

for (const [name, i, options] of cases) {
  const cwd = dir + '/' + name
  mkdirSync(cwd, { recursive: true })
  const score = scores[i],
    style = { ...defaults, ...options }
  assert.deepEqual(nabcIssues(score, style), [])
  const sheet = layout(score, style)
  const runs = sheet.systems.flatMap((r) => r.columns.flatMap((c) => c.runs))
  assert.equal(runs.length, [20, 59, 22][i])
  for (const item of runs) {
    assert(
      item.font === sheet.placement.above
        ? item.y + item.run.bottom < 0
        : item.y + item.run.top > 0,
    )
  }
  const paper = printDefaults(style)
  const { pages } = paginate([score], style, paper, new Set())
  assert.equal(pages.length, 1)
  const pdf = vectorPdf(
    await Promise.all(pages.map((p) => render(p, style))),
    paper.width,
    paper.height,
    style.musicFont,
  )
  const path = cwd + '/notker.pdf'
  writeFileSync(path, new Uint8Array(await pdf.arrayBuffer()))
  const fonts = [...new Set(runs.map((r) => r.font))]
  assert.equal(fonts.length, i ? 1 : 2)
  const source = latexSource(score, style)
  const begin = '\\begin{document}'
  if (i === 0)
    assert(source.includes('\\gresetnabcalignment[' + (name === 'triplex' ? 2 : 1) + ']{neume}'))
  copyFileSync(files[i], cwd + '/partitura.gabc')
  copyFileSync('tests/dominus-dixit/glyphs.lua', cwd + '/glyphs.lua')
  writeFileSync(
    cwd + '/main.tex',
    source.replace(
      begin,
      begin +
        fonts
          .map((f) => '\\directlua{notker_nabc_family="' + f + '";dofile("glyphs.lua")}')
          .join(''),
    ),
  )
  if (compare) {
    for (const f of fonts) rmSync(cwd + '/' + f + '.json', { force: true })
    execFileSync(gregorio, ['-o', cwd + '/partitura.gtex', cwd + '/partitura.gabc'], {
      stdio: 'inherit',
    })
    const fields = Array.from(
      readFileSync(cwd + '/partitura.gtex', 'utf8').matchAll(
        /\\GreNABCNeumes\{(\d+)\}\{([^}]*)\}/g,
      ),
      (m) => [Number(m[1]) - 1, m[2]],
    )
    assert.deepEqual(
      fields,
      runs.map((item) => [item.layer, item.source]),
    )
    for (let pass = 0; pass < 2; pass++)
      execFileSync('lualatex', ['-halt-on-error', '-interaction=batchmode', 'main.tex'], {
        cwd,
        env,
        stdio: 'inherit',
      })
    assert.match(readFileSync(cwd + '/main.log', 'utf8'), /gregoriotex.*6\.2\.0/i)
  }
  if (i === 0) {
    checkBands(path, sheet.placement)
    if (compare) checkBands(cwd + '/main.pdf', sheet.placement)
  }
  for (const font of fonts) {
    const items = runs.filter((r) => r.font === font)
    const expected = items.flatMap((r) => r.run.signs.map((s) => s.char.codePointAt(0)))
    assert.equal(expected.length, i === 0 ? (font === 'gregall' ? 14 : 13) : i === 1 ? 74 : 34)
    const extracted = JSON.parse(
      run('python3', ['-B', 'tests/dominus-dixit/glyphs.py', path, font]),
    )
    assert.deepEqual(extracted, expected, name + ' PDF ' + font)
    if (compare) {
      const actual = JSON.parse(readFileSync(cwd + '/' + font + '.json', 'utf8'))
      if (font === 'grelaon' && i === 0) {
        // A 6.2 separa a letra externa quando há uma letra central. A fonte
        // oferece também a variante única, preferida pelo Notker.
        const cp = (code) => character(font, code).codePointAt(0)
        const index = expected.indexOf(cp('trsun1lsa3lsa5'))
        assert(index >= 0)
        const expanded = expected.toSpliced(index, 1, cp('trsun1lsa5'), cp('lsa'))
        assert.deepEqual(actual, expanded)
        console.log(name, font, 'trsun1lsa3lsa5 em um glifo no Notker e dois no GregorioTeX')
        continue
      }
      assert.deepEqual(actual, expected, name + ' GregorioTeX ' + font)
    }
    console.log(
      name,
      font,
      items.length,
      'campos,',
      expected.length,
      compare ? 'glifos iguais ao GregorioTeX' : 'glifos no PDF',
    )
  }
}
