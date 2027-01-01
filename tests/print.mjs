import assert from 'node:assert/strict'
import { mkdirSync, writeFileSync, readFileSync } from 'node:fs'
import { renderToString } from 'vue/server-renderer'
import { prepare } from './print-render.mjs'
const dir = 'target/print'
mkdirSync(dir, {recursive:true})
const newSource = dir + '/criacao.gabc'
writeFileSync(newSource,'name: Exercício de criação;\n%%\n(c4) Ky(gvh)ri(g)e(g) (::)\n')
const {
  scores,
  run,
  render,
  parse,
  defaults,
  readEngraving,
  printDefaults,
  paginate,
  vectorPdf,
  layout,
  lineGap,
  files,
  fontData,
  knownFont,
  fontPath,
  loadedFonts,
  musicFonts,
  textFonts,
  shapeNabc,
  latexSource,
  printable,
  editorBookletLayout,
  bookletBefore,
} = await prepare(dir, [
  'tests/visual/scores/132.gabc',
  'tests/visual/scores/9492.gabc',
  newSource,
  'examples/edicao-06-nabc.gabc',
  'tests/elisoes.gabc',
])
const ties = scores.pop()
const nabc = scores.pop()
const created = scores.pop()
const elision = structuredClone(created)
elision.groups.find(group => group.lyric).lyric = 'A<e>u</e>'
assert.deepEqual(Object.keys(files), [], 'fontes não devem ser incorporadas na inicialização')
assert(knownFont('gregorio-op') && knownFont('TeX Gyre Termes'))
assert(!knownFont('Fonte inexistente do teste'))
await assert.rejects(fontData('Fonte inexistente do teste'), /indisponível/)
const reduced = await renderToString(await printable(elision, defaults))
assert.deepEqual(Object.keys(files).sort(), [fontPath(defaults.musicFont), fontPath(defaults.textFont)].sort())
assert.equal(files[fontPath('gregorio-op')], undefined)
const simultaneous = await Promise.all([fontData('gregorio-op'), fontData('gregorio-op')])
assert.equal(simultaneous[0], simultaneous[1])
assert.match(simultaneous[0], /^data:font\/ttf;base64,/)
const reducedSpan = reduced.match(/<tspan[^>]*>u<\/tspan>/)?.[0]
assert(reducedSpan, reduced.match(/<tspan[^>]*>.{0,24}/g))
assert.match(reducedSpan, /font-style="italic"/)
assert.match(reducedSpan, /font-size="/)
// A prévia posiciona os arcos e o PDF os desenha como vetores (sem fonte especial).
const tiedStyle = { ...defaults, initialLines: '0', lyricTie: 'doubletie' }
const tiedSheet = layout(ties, tiedStyle)
const tiedCols = tiedSheet.systems.flatMap(row => row.columns).filter(c => c.tied)
assert.equal(tiedCols.find(c => c.lyric === 'a~ó').tied.flatMap(p => p.paths).length, 2)
assert.equal(tiedCols.find(c => c.lyric === 'e~o').tied.flatMap(p => p.paths).length, 1)
for (const lyricTie of ['undertie', 'doubletie']) {
  const engraving = { ...tiedStyle, lyricTie }
  const tiedPages = paginate([ties], engraving, printDefaults(engraving)).pages
  const tiedRoots = await Promise.all(tiedPages.map(page => render(page, engraving)))
  const tiedPdf = await vectorPdf(tiedRoots, 210, 297, engraving.musicFont)
  assert(tiedPdf.size > 1000)
  writeFileSync(dir + '/elisoes-' + lyricTie + '.pdf', new Uint8Array(await tiedPdf.arrayBuffer()))
}
assert.match(latexSource(ties, tiedStyle), /\\gresetlyrictie\{doubletie\}/)

const style = {
  ...defaults,
  title: true,
  initialLines: '2',
  rubricColor: '#b22222',
  staffColor: '#822522',
}
const a4 = {
  ...printDefaults(style),
  header: 'Cânticos · São Paulo',
  footer: '℣. Versículo e ℟. Resposta',
}
const a5 = { ...a4, width: 148, height: 210, margin: 12 }
const custom = { ...a4, width: 165, height: 120, margin: 10 }
const count = (pages) => pages.flatMap((p) => p.fragments.flatMap((f) => f.sheet.systems)).length
const all = (scores, paper, style, breaks = []) => paginate(scores, style, paper, new Set(breaks))
assert.throws(() => all([], a5, style), /Adicione/)
assert.throws(() => all(scores, { ...a5, width: NaN }, style), /largura/)
assert.throws(() => all(scores, { ...a5, margin: 65 }, style), /margens/)
assert.throws(() => all(scores, { ...a5, width: 100, height: 80, margin: 17 }, style), /altura/)
const regular = all(scores, a4, style)
assert(!regular.choices.some((c) => c.key === '0:1'))
assert.equal(all(scores, a4, style, ['0:2']).pages[0].fragments[0].sheet.systems.length, 2)
assert.equal(all(scores, { ...a4, separate: true }, style).pages[0].fragments.length, 1)
assert(count(all(scores, a5, style).pages) >= count(regular.pages))
assert.equal(
  all([scores[0]], { ...printDefaults(style), numbered: false }, style).pages[0].labels.length,
  0,
)
// Os blocos editoriais criam fronteiras entre sistemas, não no meio
// da música. Refluxo A5 conserva o grupo de ancoragem e os glifos.
const gapStyle = { ...style, initialLines: '1' }
const gaps = all(scores, a4, gapStyle).gaps
const gap = gaps.find(g => g.piece === 0 && g.row > 1)
assert(gap)
const jpeg = run('python3', ['-c', `from PIL import Image
import io,base64
im=Image.new('RGB',(40,20),'#84623a')
b=io.BytesIO(); im.save(b,format='JPEG')
print(base64.b64encode(b.getvalue()).decode())`]).trim()
const blocks = new Map([[scores[0], [
  {id:1,before:gap.before,kind:'text',text:'Texto editorial de teste.\nUma segunda linha.'},
  {id:2,before:gap.before,kind:'image',src:'data:image/jpeg;base64,'+jpeg,width:40,height:20,name:'teste.jpg',percentage:40},
]]])
// A folha do editor usa as mesmas fronteiras da impressão, deslocando
// sistemas inteiros e preservando os índices usados pela edição musical.
const baseSheet=layout(scores[0],gapStyle,false,undefined,undefined,new Set([gap.before]))
const editor=editorBookletLayout(baseSheet,gapStyle,blocks.get(scores[0]),true,false)
assert.equal(editor.blocks.length,2)
assert(editor.gaps.some(g=>g.before===gap.before))
assert.deepEqual(editor.sheet.systems.map(bookletBefore),baseSheet.systems.map(bookletBefore))
assert(editor.sheet.height>baseSheet.height)
for(const b of [...editor.blocks,...editor.gaps])for(const row of editor.sheet.systems)
  assert(b.y+b.height<=row.y-row.ascent+0.01||b.y>=row.y+row.lyricY+row.below-0.01,'editor sobrepõe pauta')
const capSheet=layout(scores[0],style)
const capEditor=editorBookletLayout(capSheet,style,[],true,false)
assert(!capEditor.gaps.some(g=>g.row<=2),'capitular não pode ser separada')
for (const paper of [a4,a5]) {
  const composed = paginate(scores, gapStyle, paper, new Set(), blocks)
  const printed = composed.pages.flatMap(p=>p.blocks)
  assert.equal(printed.filter(b=>b.kind==='image').length,1)
  assert(printed.some(b=>b.kind==='text'&&b.text.includes('Texto editorial')))
  const rows = composed.pages.flatMap(p=>p.fragments.filter(f=>f.score===scores[0]).flatMap(f=>f.sheet.systems))
  assert(rows.some(row=>Math.min(row.columns[0].index,row.clefGroup??Infinity)===gap.before))
  const noteIndices = rows.flatMap(row=>row.columns.flatMap(c=>c.glyphs.filter(g=>g.symbol.kind==='note').map(g=>g.symbol.index)))
  assert.equal(new Set(noteIndices).size,noteIndices.length)
  for (const page of composed.pages) for (const block of page.blocks) {
    const top = block.kind==='text' ? block.y-block.size : block.y
    const bottom = block.kind==='text' ? block.y : block.y+block.height
    for (const row of page.fragments.flatMap(f=>f.sheet.systems))
      assert(bottom <= row.y-row.ascent+0.01 || top >= row.y+row.lyricY+row.below-0.01, 'bloco sobrepõe pauta')
  }
  const roots = await Promise.all(composed.pages.map(p=>render(p,gapStyle)))
  const pdf = await vectorPdf(roots,paper.width,paper.height,gapStyle.musicFont)
  const file = dir+'/livreto-'+paper.width+'.pdf'
  writeFileSync(file,new Uint8Array(await pdf.arrayBuffer()))
  assert.match(run('pdftotext',[file,'-']),/Texto editorial de teste/)
  assert.match(run('pdfimages',['-list',file]),/40\s+20\s+rgb/)
  run('gs',['-q','-dBATCH','-dNOPAUSE','-dPDFSTOPONERROR','-sDEVICE=nullpage',file])
}
console.log('Livreto: texto e JPEG entre pautas, refluxo A4/A5 e PDF verificados.')
async function check(key, paper, engraving, pieces) {
  const { pages } = all(pieces, paper, engraving)
  const parts = pages.flatMap((p) => p.fragments)
  assert.equal(parts.filter((f) => f.sheet.headings.length).length, pieces.length)
  assert.equal(parts.filter((f) => f.sheet.initial).length, pieces.length)
  assert.deepEqual(
    parts.flatMap((f) => f.sheet.systems.flatMap((row) => row.columns.map((c) => c.index))),
    pieces.flatMap((s) =>
      layout(s, engraving, false, paper).systems.flatMap((row) => row.columns.map((c) => c.index)),
    ),
  )
  for (const p of pages) {
    assert(Math.abs(p.width / p.height - paper.width / paper.height) < 1e-6)
    for (const row of p.fragments.flatMap((f) => f.sheet.systems)) {
      assert(row.y >= (p.height * paper.margin) / paper.height)
      assert(row.y + row.lyricY < p.height * (1 - paper.margin / paper.height))
    }
  }
  const roots = await Promise.all(pages.map((p) => render(p, engraving)))
  const file = dir + '/' + key + '.pdf'
  const pdf = await vectorPdf(roots, paper.width, paper.height, engraving.musicFont)
  writeFileSync(file, new Uint8Array(await pdf.arrayBuffer()))
  const info = run('pdfinfo', [file])
  assert.equal(Number(info.match(/Pages:\s+(\d+)/)[1]), pages.length)
  const [, w, h] = info.match(/Page size:\s+([\d.]+) x ([\d.]+)/)
  assert(
    Math.abs((+w * 25.4) / 72 - paper.width) < 0.01 &&
      Math.abs((+h * 25.4) / 72 - paper.height) < 0.01,
  )
  assert.equal(run('pdfimages', ['-list', file]).trim().split('\n').length, 2)
  const fonts = run('pdffonts', [file]).trim().split('\n').slice(2)
  assert(fonts.length >= 3 && fonts.every((s) => /yes\s+yes\s+yes/.test(s)))
  const text = run('pdftotext', [file, '-'])
  assert.equal(text.match(/São Paulo/g)?.length, pages.length)
  assert.match(text, /℣/)
  assert.match(text, /℟/)
  run('gs', ['-q', '-dBATCH', '-dNOPAUSE', '-dPDFSTOPONERROR', '-sDEVICE=nullpage', file])
  if (['A4', 'nabc', 'criacao'].includes(key)) {
    const baseline = await vectorPdf(roots, paper.width, paper.height, engraving.musicFont, false)
    const full = dir + '/' + key + '-full.pdf'
    writeFileSync(full, new Uint8Array(await baseline.arrayBuffer()))
    assert(pdf.size < baseline.size * 0.5, key + ': redução insuficiente')
    assert.equal(text, run('pdftotext', [full, '-']))
    for (let page = 1; page <= pages.length; page++) {
      for (const [input, tag] of [[file, 'subset'], [full, 'full']])
        run('pdftoppm', ['-r', '100', '-f', String(page), '-l', String(page), '-singlefile', input, dir + '/' + key + '-' + tag])
      assert(readFileSync(dir + '/' + key + '-subset.ppm').equals(readFileSync(dir + '/' + key + '-full.ppm')), key + ': alteração visual')
    }
    console.log(key, baseline.size, '→', pdf.size, 'bytes; imagem e texto idênticos')
  }
  console.log(key, pages.length, 'página(s),', count(pages), 'pautas,', fonts.length, 'fontes')
  return pages.length
}
const runs = (sheet) => sheet.systems.flatMap((r) => r.columns.flatMap((c) => c.runs))
const triple = layout(nabc, style)
const chants = runs(triple)
assert(chants.length > 30)
assert.deepEqual(
  chants.flatMap((r) => r.run.unsupported),
  [],
)
assert.deepEqual(
  chants.slice(2, 6).map((r) => [r.font, r.first, r.source]),
  [
    ['gregall', 2, 'vi'],
    ['grelaon', 2, 'un'],
    ['gregall', 3, 'ta'],
    ['grelaon', 3, 'vi'],
  ],
)
const plain = layout(nabc, { ...style, nabcMode: 'hidden' })
assert.equal(runs(plain).length, 0)
assert(plain.systems[0].ascent < triple.systems[0].ascent)
assert(triple.systems[0].lyricY > plain.systems[0].lyricY)
assert.equal(runs(layout(nabc, { ...style, firstNabc: 'grelaon' }))[0].font, 'grelaon')

function checkPlacement(options, above, below) {
  const sheet = layout(nabc, { ...style, ...options })
  const fields = (list) => list.map((r) => [r.font, r.layer, r.first, r.source])
  assert.deepEqual(
    fields(runs(sheet)),
    fields(chants.filter((r) => r.font === above || r.font === below)),
  )
  for (const row of sheet.systems) {
    assert.equal(row.below, 0)
    for (const col of row.columns)
      for (const { run, font, x, y } of col.runs) {
        assert(x + run.left >= -col.musicLeft - 1e-6 && x + run.right <= col.musicRight + 1e-6)
        if (font === below)
          assert(
            y + run.top > (nabc.lines - 1) * lineGap &&
              y + run.bottom <= row.lyricY - sheet.textSize * 0.9 + 0.01,
          )
        else {
          assert.equal(font, above)
          assert(y + run.bottom < 0 && y + run.top >= -row.ascent - 0.01)
        }
      }
  }
}
checkPlacement({}, 'grelaon', 'gregall')
const inverted = { nabcMode: 'triplex', nabcTop: 'gregall' }
checkPlacement(inverted, 'gregall', 'grelaon')
checkPlacement({ nabcMode: 'above' }, 'gregall')
for (const nabcSingle of ['gregall', 'grelaon']) {
  checkPlacement({ nabcMode: 'above', nabcSingle }, nabcSingle)
  checkPlacement({ nabcMode: 'below', nabcSingle }, undefined, nabcSingle)
}
// Somente o segundo campo contém neumas na peça inteira.
const sparse = structuredClone(nabc)
for (const group of sparse.groups) for (const s of group.segments) s.fields[0] = ''
assert.deepEqual(layout(sparse, style).placement, { above: 'grelaon', first: 'gregall' })
assert.equal(runs(layout(sparse, { ...style, nabcMode: 'below', nabcSingle: 'gregall' })).length, 0)
const preferences = (saved) => {
  globalThis.localStorage = { getItem: () => JSON.stringify(saved) }
  try {
    return readEngraving()
  } finally {
    delete globalThis.localStorage
  }
}
assert.deepEqual(preferences(inverted), { ...defaults, ...inverted })
assert.equal(preferences({ gall: false, laon: false }).nabcMode, 'hidden')
assert.equal(preferences({ gall: false }).nabcSingle, 'grelaon')
assert.equal(preferences({ laon: false }).nabcMode, 'below')
assert.equal(preferences({ nabcMode: 'invalid' }).nabcMode, 'auto')
// São Galo gravado pela 0.2.0 era só o valor inicial; gravado depois, é uma escolha.
assert.equal(preferences({ firstNabc: 'gregall' }).firstNabc, 'auto')
assert.equal(preferences({ firstNabc: 'gregall', version: 2 }).firstNabc, 'gregall')
assert.equal(preferences({ firstNabc: 'grelaon' }).firstNabc, 'grelaon')
assert.equal(preferences({ gallAlignment: 'neume' }).gallAlignment, 'neume')
assert.equal(preferences({ laonAlignment: 'invalid' }).laonAlignment, 'full')
assert.equal(
  shapeNabc('vi', 'gregall', 100).signs[0].char,
  shapeNabc('vihh', 'gregall', 100).signs[0].char,
)
assert(shapeNabc('vihh', 'gregall', 100).signs[0].y < 0)
assert.deepEqual(shapeNabc('pe!vi/visu2cllsc3', 'gregall', 100).unsupported, [])
assert.deepEqual(shapeNabc('un/pecllti2', 'grelaon', 100).unsupported, [])
assert.deepEqual(shapeNabc('zz', 'gregall', 100).unsupported, ['zz'])
const svg = await renderToString(await printable(nabc, style))
assert.equal(svg.match(/data:font\/ttf;base64,/g).length, 3)
assert(svg.includes('data-segment="1"'))
const tex = latexSource(nabc, style)
assert(tex.includes('gresetnabcfont[1]{grelaon}') && tex.includes('gresetnabcfont[2]{gregall}'))
assert(tex.includes('\\ifnum#1=2\\relax\\NotkerNeumes{1}'))
const flippedTex = latexSource(nabc, { ...style, ...inverted })
assert(flippedTex.includes('gresetnabcfont[1]{gregall}'))
assert(flippedTex.includes('abovelinesnabc}{\\color{nkGall}'))
assert(flippedTex.includes('belowlinesnabc}{\\color{nkLaon}'))
assert(flippedTex.includes('\\ifnum#1=1\\relax\\NotkerNeumes{1}'))
const bottomOnly = { ...style, nabcMode: 'below', nabcSingle: 'grelaon' }
const bottomTex = latexSource(nabc, bottomOnly)
assert(bottomTex.includes('gresetnabc{1}{invisible}'))
assert(bottomTex.includes('gresetnabc{2}{visible}'))
assert(bottomTex.includes('gresetnabcfont[2]{grelaon}'))
assert(bottomTex.includes('\\ifnum#1=2\\relax\\NotkerNeumes{1}'))
const bottomSvg = await renderToString(await printable(nabc, bottomOnly))
assert(!bottomSvg.includes('gregall') && bottomSvg.includes('grelaon'))
assert(
  latexSource(nabc, { ...style, nabcMode: 'hidden' }).includes(
    '\\renewcommand{\\GreNABCNeumes}[4]{}',
  ),
)
writeFileSync(dir + '/nabc.tex', tex)
await check('nabc-invertido', a5, { ...style, ...inverted }, [nabc])
await check('nabc-laon', a5, bottomOnly, [nabc])
assert.doesNotMatch(run('pdffonts', [dir + '/nabc-laon.pdf']), /gregall/)
await check(
  'nabc',
  a5,
  { ...style, initialLines: '1', nabcSize: 120, lastLine: 'justify', staffColor: '#252525' },
  [nabc],
)
const embedded = run('pdffonts', [dir + '/nabc.pdf'])
assert.match(embedded, /gregall/)
assert.match(embedded, /grelaon/)

assert((await check('A5', a5, style, scores)) > 1)
await check('A4', a4, style, scores)
await check('criacao', a4, style, [created])
// O SSR emite atributos de escopo no formato HTML; o XMLSerializer do
// navegador escreve valores vazios neles. Remova-os como em print-render.mjs.
const createdSvg = (await renderToString(await printable(created, style))).replace(/ data-v-[a-f0-9]+(?=[ >])/g, '')
assert(createdSvg.includes('data:font/'))
assert.doesNotMatch(createdSvg, /NaN|Infinity/)
parse(createdSvg) // a saída SVG é XML válido
writeFileSync(dir+'/criacao.svg',createdSvg)
assert.match(run('pdftotext',[dir+'/criacao.pdf','-']),/Exercício de criação/)
await check('custom', custom, style, scores)
for (const [i, musicFont] of musicFonts.entries()) {
  await check(musicFont, a4, { ...style, musicFont, textFont: textFonts[i % textFonts.length] }, [
    scores[0],
  ])
}
// Uma fonte do sistema usa os mesmos caminhos das embutidas depois de carregada.
const system = 'Fonte do Sistema 3'
assert.equal(preferences({ initialFont: system }).initialFont, defaults.initialFont)
files[fontPath(system)] = await fontData('TeX Gyre Termes')
loadedFonts.add(system)
assert.equal(preferences({ initialFont: system }).initialFont, system)
const capital = { ...style, initialFont: system }
await check('sistema', a4, capital, [scores[0]])
assert.match(run('pdffonts', [dir + '/sistema.pdf']), /TeXGyreTermes/)
const systemSvg = (await renderToString(await printable(scores[0], capital))).replaceAll('&quot;', '"')
assert(systemSvg.includes(`@font-face{font-family:"${system}";src:url(data:`))
// O compilador Vue pode inserir espaços de formatação antes da letra.
async function singleWord(word) {
  const root = {
    tag: 'svg',
    attrs: { viewBox: '0 0 100 100' },
    children: [{ tag: 'text', attrs: { x: '10', y: '40' }, children: [word] }],
  }
  return new Uint8Array(await (await vectorPdf([root], 100, 100, style.musicFont)).arrayBuffer())
}
assert.deepEqual(await singleWord('  ma  '), await singleWord('ma'))
// A camada de maestro usa as mesmas coordenadas da partitura paginada e exportada.
const conductorMarks=[
  {note:0,color:'#bd2525',shape:{type:'circle'}},
  {note:1,color:'#2459b7',shape:{type:'text',text:'Maestro',at:[0,-160]}},
  {note:2,color:'#227749',shape:{type:'draw',points:[[0,0],[100,-100],[200,0]]}},
]
const maestroSVG=await renderToString(await printable(created,style,conductorMarks))
assert.equal((maestroSVG.match(/data-maestro-mark=/g)??[]).length,3)
assert(!((await renderToString(await printable(created,style))).includes('data-maestro-mark=')))
const maestroPages=all([created],a4,style).pages
const markedRoots=await Promise.all(maestroPages.map(p=>render(p,style,new Map([[created,conductorMarks]]))))
const maestroPdf=dir+'/maestro.pdf'
writeFileSync(maestroPdf,new Uint8Array(await (await vectorPdf(markedRoots,210,297,style.musicFont)).arrayBuffer()))
assert.match(run('pdftotext',[maestroPdf,'-']),/Maestro/)
run('gs',['-q','-dBATCH','-dNOPAUSE','-dPDFSTOPONERROR','-sDEVICE=nullpage',maestroPdf])
// A partitura moderna vem pronta do Rust: contornos preenchidos, linhas e texto.
const modernSvg = run('cargo', [
  'run', '-q', '--locked', '--offline', '-p', 'notker-render', '--',
  'tests/visual/scores/9492.gabc', '--modern', 'treble8', '--transpose', '2',
])
const modernPdf = dir + '/moderna.pdf'
writeFileSync(
  modernPdf,
  new Uint8Array(await (await vectorPdf([parse(modernSvg)], 210, 297, '')).arrayBuffer()),
)
assert.match(run('pdftotext', [modernPdf, '-']), /San/)
assert.doesNotMatch(run('pdffonts', [modernPdf]), /greciliae/i)
run('gs', ['-q', '-dBATCH', '-dNOPAUSE', '-dPDFSTOPONERROR', '-sDEVICE=nullpage', modernPdf])
