// Protótipo sem dependências de um motor HTML. Produz as mesmas unidades que
// serão entregues a cada motor em L24b e um PDF de referência com composição
// explícita. Os arquivos HTML são autossuficientes e não executam scripts.
import assert from 'node:assert/strict'
import { mkdirSync, writeFileSync, readFileSync } from 'node:fs'
import { h } from 'vue'
import { parse as parseHtml } from '@vue/compiler-dom'
import { renderToString } from 'vue/server-renderer'
import { prepare } from './print-render.mjs'

const dir = 'target/folio'
mkdirSync(dir, { recursive: true })
const source = dir + '/exercicio.gabc'
const phrases = [
  'Lu(gh|pe|pe)mi(i|vi|un)ne(hg|cl|cl) no(f|ta|un)vo.(g.|pu|pu)',
  'Vo(hi|pe|pe)ces(g|vi|un) len(h|vi|un)te(ig|cl|cl) flu(f|ta|un)unt.(g.|pu|pu)',
  'Pa(fg|pe|pe)cis(h|vi|un) ver(g|ta|un)ba(hi|pe|pe) so(h|vi|un)nant.(f.|pu|pu)',
]
writeFileSync(
  source,
  String.raw`name: Exercício editorial;
commentary: Referência local;
mode: 1;
nabc-lines: 2;
%%
(c4) Lu<alt>\NotkerCifra{Am}</alt>(gh|pe|pe)mi(i|vi|un)ne(hg|cl|cl) no(f|ta|un)vo.(g.|pu|pu) (::z)
` +
    Array.from(
      { length: 20 },
      (_, i) => phrases[i % phrases.length] + (i % 3 === 2 && i !== 19 ? ' (::z)' : ' (::)'),
    ).join('\n'),
)
const {
  scores: [score],
  defaults,
  layout,
  folioUnits,
  parseFolioChant,
  FolioMusic,
  paginate,
  printDefaults,
  bookletBefore,
  vectorPdf,
  parse,
  run,
  fontPath,
} = await prepare(dir, [source])
const style = { ...defaults, initialLines: '2', nabcMode: 'triplex', chords: true, title: true }
const jpeg = run('python3', [
  '-c',
  `from PIL import Image,ImageDraw
import io,base64
im=Image.new('RGB',(320,100),'#f6e8ce')
d=ImageDraw.Draw(im)
d.rectangle((8,8,312,92),outline='#824234',width=3)
d.line((30,50,290,50),fill='#824234',width=2)
d.ellipse((140,30,180,70),fill='#824234')
b=io.BytesIO(); im.save(b,format='JPEG')
print(base64.b64encode(b.getvalue()).decode())`,
]).trim()
const image = 'data:image/jpeg;base64,' + jpeg
const wide = layout(score, style, false, { width: 186, margin: 1 })
assert(wide.systems.length > 4 && wide.initial)
const anchor = wide.systems.findIndex((_, i) => i >= 2 && wide.systems[i - 1].forced)
assert(anchor >= 2)
const before = bookletBefore(wide.systems[anchor])
const blocks = [{ id: 1, before, kind: 'text', text: 'Rubrica antiga entre pautas.' }]
const marks = [
  { note: 7, color: '#bd2525', shape: { type: 'circle' } },
  { note: 30, color: '#2459b7', shape: { type: 'text', text: 'Maestro', at: [-25, -450] } },
]
const unchanged = JSON.stringify(score)
// O Node não possui DOM HTML. Adapta a árvore do parser Vue à pequena
// interface de leitura da diretiva. Os mesmos casos podem usar o template
// inerte do navegador; nenhuma compilação ou execução de HTML é feita.
function inertDocument() {
  const parseOptions = { comments: true, whitespace: 'preserve', parseMode: 'html' }
  function adapt(ast) {
    if (ast.type === 2 || ast.type === 3)
      return { nodeType: ast.type === 2 ? 3 : 8, textContent: ast.content }
    assert.equal(ast.type, 1)
    const attributes = ast.props.map((p) => {
      assert.equal(p.type, 6)
      return { name: p.name, value: p.value?.content ?? '' }
    })
    const childNodes = ast.children.map(adapt)
    const descendants = (nodes) => nodes.flatMap((n) => [n, ...descendants(n.childNodes ?? [])])
    return {
      nodeType: 1,
      localName: ast.tag,
      attributes,
      childNodes,
      getAttribute: (name) => attributes.find((a) => a.name === name)?.value ?? null,
      querySelector: (selector) =>
        descendants(childNodes).find((n) => selector.split(', ').includes(n.localName)) ?? null,
      innerHTML: ast.children.map((n) => n.loc.source).join(''),
    }
  }
  return {
    createElement(tag) {
      assert.equal(tag, 'template')
      return {
        set innerHTML(source) {
          this.content = { childNodes: parseHtml(source, parseOptions).children.map(adapt) }
        },
      }
    },
  }
}
const parseChant = (source) => parseFolioChant(source, inertDocument())
const sourceText = readFileSync(source, 'utf8')
const transposedSource = dir + '/exercicio-altura.gabc'
const changedSource = dir + '/exercicio-estrutura.gabc'
writeFileSync(transposedSource, sourceText.replace('(gh|pe|pe)', '(fh|pe|pe)'))
writeFileSync(changedSource, sourceText.replace('mi(i|vi|un)', 'ma(i|vi|un)'))
const [[basisScore, basis], [pitchScore, pitchBasis], [changedScore, changedBasis]] = run('cargo', [
  'run',
  '-q',
  '--locked',
  '--offline',
  '-p',
  'notker-desktop',
  '--example',
  'visual',
  '--',
  '--booklet-basis',
  source,
  transposedSource,
  changedSource,
])
  .trim()
  .split('\n')
  .map((line) => JSON.parse(line))
assert.deepEqual(basisScore, score)
assert.notDeepEqual(pitchScore, score)
assert.equal(basis, pitchBasis, 'mudar apenas altura conserva a âncora')
assert.notEqual(basis, changedBasis, 'mudar a estrutura exige revisão')
// Escolha uma palavra posterior à capitular e ao bloco antigo que não
// comece uma pauta na gravura original de largura inteira.
const insertAt = score.groups.findIndex(
  (g, i) =>
    i > before + 3 &&
    g.lyric.startsWith('Pa') &&
    !wide.systems.some((row) => bookletBefore(row) === i),
)
assert(insertAt > before)
const richOne =
  '<p class="rubrica">Todos fazem uma breve pausa.</p><p style="text-align:center">Texto <strong>em destaque</strong>, com <em>itálico</em> e estilo próprio.</p>'
const richTwo = '<table><tbody><tr><td>℣. Oremos.</td><td>℟. Amém.</td></tr></tbody></table>'
const signatureAttr = ' basis="' + basis + '"'
const positionAttr = 'before="' + insertAt + '"'
const markup =
  '<notker-chant ref="c1"' +
  signatureAttr +
  '>\n' +
  '  <!-- As duas inserções compartilham a fronteira musical. -->\n' +
  '  <notker-insert ' +
  positionAttr +
  '>' +
  richOne +
  '</notker-insert>\n' +
  '  <notker-insert ' +
  positionAttr +
  '>' +
  richTwo +
  '</notker-insert>\n' +
  '</notker-chant>'
writeFileSync(dir + '/ocorrencia.html', markup)
const rich = parseChant(markup)
assert.deepEqual(rich, {
  ref: 'c1',
  basis,
  inserts: [
    { before: insertAt, html: richOne },
    { before: insertAt, html: richTwo },
  ],
})
const interruption = { chant: rich, resolvedRef: 'c1', currentBasis: basis }
assert.deepEqual(parseChant('<notker-chant ref="c1"></notker-chant>').inserts, [])
assert.throws(() => parseChant(markup.replace(signatureAttr, '')), /assinatura/)
assert.throws(() => parseChant(markup.replace('ref="c1"', 'ref="c1" onclick="x()"')), /Atributo/)
assert.throws(() => parseChant(markup.replace(positionAttr, 'before="0"')), /Fronteira/)
assert.throws(() => parseChant(markup.replace(positionAttr, 'before="1.5"')), /Fronteira/)
assert.throws(
  () => parseChant(markup.replace(positionAttr, 'before="' + (insertAt + 1) + '"')),
  /ordem/,
)
assert.throws(
  () => parseChant(markup.replace(richOne, '<notker-chant ref="c2"></notker-chant>')),
  /aninhar/,
)
assert.throws(
  () =>
    parseChant(
      markup.replace('<!-- As duas inserções compartilham a fronteira musical. -->', 'Texto solto'),
    ),
  /somente/,
)
assert.throws(() => parseChant(markup + '<p>Fora</p>'), /única ocorrência/)
const anchorSpace = { widthMm: 186, heightMm: 200 }
assert.throws(
  () =>
    folioUnits(changedScore, style, 'mudou', anchorSpace, [], [], {
      ...interruption,
      currentBasis: changedBasis,
    }),
  /estrutura musical mudou/,
)
assert.throws(
  () =>
    folioUnits(score, style, 'outra', anchorSpace, [], [], { ...interruption, resolvedRef: 'c2' }),
  /referência/,
)
assert(
  folioUnits(pitchScore, style, 'altura', anchorSpace, [], [], {
    ...interruption,
    currentBasis: pitchBasis,
  }).some((f) => f.kind === 'html'),
)
const at = (before) => ({
  ...interruption,
  chant: { ...rich, inserts: [{ before, html: richOne }] },
})
assert.throws(
  () => folioUnits(score, style, 'fora', anchorSpace, [], [], at(score.groups.length)),
  /Fronteira/,
)
const firstNote = score.groups.findIndex((g) => g.symbols.some((s) => s.kind === 'note'))
assert.throws(
  () => folioUnits(score, style, 'capitular', anchorSpace, [], [], at(firstNote + 1)),
  /capitular ou a posição/,
)
// Legado e HTML podem coexistir na mesma fronteira, em ordem previsível.
const shared = folioUnits(score, style, 'juntos', anchorSpace, blocks, [], at(before))
const sharedIndex = shared.findIndex((u) => u.kind === 'editorial')
assert.equal(shared[sharedIndex + 1].kind, 'html')
assert.equal(bookletBefore(shared[sharedIndex + 2].sheet.systems[0]), before)
const fontNames = new Set([
  style.musicFont,
  style.textFont,
  style.titleFont,
  style.subtitleFont,
  style.commentaryFont,
  style.aboveFont,
  style.initialFont,
  style.modeFont,
  'gregall',
  'grelaon',
  'TeX Gyre Pagella',
])
const fontCss = [...fontNames]
  .map((name) => {
    const path = fontPath(name).replace('./fonts/', 'ui/fonts/')
    return `@font-face{font-family:"${name}";src:url(data:font/${path.endsWith('.otf') ? 'otf' : 'ttf'};base64,${readFileSync(path).toString('base64')})}`
  })
  .join('\n')

function systemSignature(rows) {
  return rows.map((row) => [
    row.clefGroup,
    row.clef,
    row.custos,
    row.columns.map((c) => [c.index, c.x, c.glyphs, c.runs, c.above]),
  ])
}

async function music(widthMm, heightMm, occurrence, editorial) {
  const space = { widthMm, heightMm }
  const units = folioUnits(score, style, occurrence, space, blocks, marks, editorial)
  const music = units.filter((u) => u.kind === 'music')
  const rows = music.flatMap((u) => u.sheet.systems)
  // A página avulsa exige pelo menos 80 mm, mas um bloco pode ser menor.
  const baseline =
    widthMm >= 80 && !editorial
      ? paginate(
          [score],
          style,
          { ...printDefaults(style), width: widthMm, height: 297, margin: 1, numbered: false },
          new Set(),
          new Map([[score, blocks]]),
        ).pages.flatMap((p) => p.fragments.flatMap((f) => f.sheet.systems))
      : layout(
          score,
          style,
          false,
          { width: widthMm, margin: 1 },
          undefined,
          new Set([
            ...blocks.map((b) => b.before),
            ...(editorial?.chant.inserts.map((i) => i.before) ?? []),
          ]),
        ).systems
  assert.deepEqual(systemSignature(rows), systemSignature(baseline))
  assert.equal(music[0].end, 2)
  assert.equal(music.filter((f) => f.sheet.initial).length, 1)
  assert.equal(music.filter((f) => f.sheet.headings.length).length, 1)
  assert.equal(units.filter((f) => f.kind === 'editorial').length, 1)
  const blockIndex = units.findIndex((f) => f.kind === 'editorial')
  assert.equal(
    bookletBefore(units.slice(blockIndex + 1).find((u) => u.kind === 'music').sheet.systems[0]),
    before,
  )
  const richUnits = units.filter((u) => u.kind === 'html')
  assert.deepEqual(
    richUnits.map((u) => ({ before: u.before, html: u.html })),
    editorial?.chant.inserts ?? [],
  )
  if (editorial) {
    const ix = units.findIndex((u) => u.kind === 'html')
    assert(ix > 0 && units[ix - 1].kind === 'music')
    assert.equal(units[ix + 1].kind, 'html')
    assert.equal(bookletBefore(units[ix + 2].sheet.systems[0]), insertAt)
    const preceding = units[ix - 1].sheet.systems.at(-1)
    const following = units[ix + 2].sheet.systems[0]
    assert.deepEqual(preceding.endClef, following.clef)
    assert.notEqual(preceding.custos, undefined, 'a pausa conserva o custos')
  }
  assert.deepEqual(
    music.flatMap((f) => f.marks.map((m) => m.note)),
    marks.map((m) => m.note),
  )
  const noteIndices = rows.flatMap((r) =>
    r.columns.flatMap((c) =>
      c.glyphs.filter((g) => g.symbol.kind === 'note').map((g) => g.symbol.index),
    ),
  )
  assert.deepEqual(
    noteIndices,
    score.groups.flatMap((c) => c.symbols.filter((g) => g.kind === 'note').map((g) => g.index)),
  )
  const rendered = []
  for (const unit of units) {
    if (unit.kind === 'editorial') {
      rendered.push({ ...unit, html: '<p class="rubrica">' + unit.block.text + '</p>' })
      continue
    }
    if (unit.kind === 'html') {
      // Somente a fonte original e confiável criada neste teste é emitida.
      // O caminho de produção exigirá o validador e o motor isolado.
      rendered.push({
        ...unit,
        html:
          '<div class="folio-insertion" data-occurrence="' +
          occurrence +
          '" data-before="' +
          unit.before +
          '">' +
          unit.html +
          '</div>',
      })
      continue
    }
    assert(unit.heightMm <= heightMm)
    assert(
      unit.sheet.systems.every(
        (r) => r.y - r.ascent >= 0 && r.y + r.lyricY + r.below <= unit.sheet.height,
      ),
    )
    assert(unit.sheet.headings.every((line) => unit.sheet.margin + line.y - line.size >= -0.01))
    const html = (
      await renderToString(h(FolioMusic, { fragment: unit, engraving: style }))
    ).replace(/ data-v-[a-f0-9]+(?=[ >])/g, '')
    assert.doesNotMatch(html, /NaN|Infinity|class="hit|clef-hit|<rect/)
    assert.equal((html.match(/data-maestro-mark=/g) ?? []).length, unit.marks.length)
    const drawing = parse(html)
    assert.equal(drawing.attrs['data-occurrence'], occurrence)
    assert.equal(drawing.attrs['data-groups'], unit.groups.join(','))
    rendered.push({ ...unit, html, drawing })
  }
  return rendered
}
function node(tag, attrs, children = []) {
  return {
    tag,
    attrs: Object.fromEntries(Object.entries(attrs).map(([k, v]) => [k, String(v)])),
    children,
  }
}
for (const [name, width, height] of [
  ['A4', 210, 297],
  ['A5', 148, 210],
]) {
  const margin = 12,
    usable = width - 2 * margin,
    available = height - 2 * margin,
    narrow = (usable - 6) / 2
  const full = await music(usable, available, 'principal')
  const repeated = await music(narrow, available, 'repeticao')
  assert(
    repeated.filter((f) => f.kind === 'music').length >
      full.filter((f) => f.kind === 'music').length,
  )
  const documentHtml = (first, copies = 1) => {
    const content = `<p class="rubrica">Rubrica de abertura.</p>
${first.map((f) => f.html).join('\n')}
<section class="estreito"><p>Oração em largura reduzida. Texto editorial original para ensaiar o fluxo tipográfico.</p>
${repeated.map((f) => f.html).join('\n')}</section>`
    return `<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><title>Folheto ${name}</title>
<style>
${fontCss}
@page{size:${name};margin:${margin}mm}
*{box-sizing:border-box}
html{font-family:"${style.textFont}",serif;color:#202020}
body{margin:0;font-size:11pt;line-height:1.35}
.capa{text-align:center;break-after:page;padding-top:25mm}
.capa img{width:70%;height:auto}
.rubrica{color:#9a2828;break-after:avoid}
.folio-insertion{margin:2mm 0}
.folio-insertion p{margin:1mm 0}
.folio-insertion table{border-collapse:collapse;width:100%;font-size:10pt}
.folio-insertion td{border:1px solid #cebcb3;padding:1mm 2mm}
.estreito{width:${narrow}mm}
.folio-copy + .folio-copy{break-before:page}
.folio-music{display:block;break-inside:avoid;page-break-inside:avoid;margin-bottom:1mm}
.sheet{display:block;margin:0;box-shadow:none;background:transparent}
.greciliae{font-family:var(--music-font,${style.musicFont});font-weight:normal;fill:currentColor}
@media screen{body{max-width:${usable}mm;margin:12mm auto}}
</style></head><body><header class="capa"><h1>Folheto de ensaio</h1><img src="${image}" alt="Ornamento geométrico"><p>Exemplo original</p></header>
${copies === 1 ? content : Array.from({ length: copies }, (_, i) =>
      `<section class="folio-copy"><h2>Ensaio longo ${i + 1}</h2>${content}</section>`,
    ).join('\n')}</body></html>`
  }
  writeFileSync(dir + '/' + name + '.html', documentHtml(full))
  const withInsertions = await music(usable, available, 'principal', interruption)
  const narrowInsertions = await music(narrow, available, 'repeticao-com-insercoes', interruption)
  assert(narrowInsertions.some((u) => u.kind === 'html'))
  assert(!repeated.some((u) => u.kind === 'html'))
  const richDoc = documentHtml(withInsertions)
  assert.equal((richDoc.match(/Todos fazem uma breve pausa/g) ?? []).length, 1)
  assert.equal((richDoc.match(/class="folio-insertion"/g) ?? []).length, 2)
  writeFileSync(dir + '/' + name + '-insercoes.html', richDoc)
  if (name === 'A5') {
    const longDoc = documentHtml(withInsertions, 6)
    assert.equal((longDoc.match(/class="folio-copy"/g) ?? []).length, 6)
    assert.equal((longDoc.match(/Todos fazem uma breve pausa/g) ?? []).length, 6)
    writeFileSync(dir + '/A5-longo.html', longDoc)
  }
  // Referência visual em PDF para conferir as unidades separadamente da futura
  // escolha do motor HTML. Cabeçalho, capa e colunas pertencem ao teste, não ao app.
  const u = full[0].sheet.width / usable
  const roots = []
  let page,
    y,
    x,
    boxes = []
  function startPage() {
    page = node('svg', { viewBox: `0 0 ${width * u} ${height * u}` }, [])
    roots.push(page)
    y = margin
    x = margin
  }
  function label(text, xMm, yMm, size = 3.8, color = '#222222') {
    page.children.push(
      node(
        'text',
        {
          x: xMm * u,
          y: yMm * u,
          'font-size': size * u,
          'font-family': style.textFont,
          fill: color,
        },
        [text],
      ),
    )
  }
  startPage()
  label('Folheto de ensaio', margin, 45, 7)
  page.children.push(
    node('image', {
      href: image,
      x: margin * u,
      y: 56 * u,
      width: usable * u,
      height: (usable / 3.2) * u,
    }),
  )
  label('Exemplo original', margin, 62 + usable / 3.2)
  startPage()
  label('Rubrica de abertura.', x, y + 4, 3.8, '#9a2828')
  y += 9
  function flow(units, w) {
    for (const f of units) {
      const h = f.kind === 'music' ? f.heightMm : 9
      if (y + h > height - margin) startPage()
      assert(y >= margin && y + h <= height - margin + 1e-6)
      const box = { page: roots.length, x, y, w, h }
      assert(
        boxes.every(
          (b) =>
            b.page !== box.page ||
            b.x + b.w <= box.x + 1e-8 ||
            box.x + box.w <= b.x + 1e-8 ||
            b.y + b.h <= box.y + 1e-8 ||
            box.y + box.h <= b.y + 1e-8,
        ),
        'sobreposição de unidades',
      )
      boxes.push(box)
      if (f.kind === 'music')
        page.children.push(
          node('g', { transform: `translate(${x * u} ${y * u})` }, f.drawing.children),
        )
      else label(f.block.text, x, y + 4, 3, '#9a2828')
      y += h + 1
    }
  }
  flow(full, usable)
  startPage()
  label('Oração em largura reduzida.', margin, y + 4, 3.8)
  y += 9
  flow(repeated, narrow)
  const output = dir + '/' + name + '-referencia.pdf'
  writeFileSync(
    output,
    new Uint8Array(await (await vectorPdf(roots, width, height, style.musicFont)).arrayBuffer()),
  )
  const extracted = run('pdftotext', [output, '-'])
  assert.equal((extracted.match(/Exercício editorial/g) ?? []).length, 2)
  assert.equal((extracted.match(/Rubrica antiga entre pautas/g) ?? []).length, 2)
  assert.equal((extracted.match(/Maestro/g) ?? []).length, 2)
  assert.match(extracted, /Folheto de ensaio/)
  assert.match(run('pdffonts', [output]), /gregall/)
  assert.match(run('pdffonts', [output]), /grelaon/)
  assert.equal(run('pdfimages', ['-list', output]).trim().split('\n').length, 3)
  run('gs', ['-q', '-dBATCH', '-dNOPAUSE', '-dPDFSTOPONERROR', '-sDEVICE=nullpage', output])
  console.log(
    name,
    roots.length,
    'páginas de referência;',
    full.length,
    repeated.length,
    'unidades',
  )
}
assert.equal(JSON.stringify(score), unchanged, 'a composição não pode alterar o modelo')
assert.throws(() => folioUnits(score, style, 'estreita', { widthMm: 30, heightMm: 180 }), /Largura/)
assert.throws(() => folioUnits(score, style, 'baixa', { widthMm: 120, heightMm: 5 }), /altura/)
assert.throws(
  () =>
    folioUnits(score, { ...style, initialSize: 400 }, 'capitular', { widthMm: 59, heightMm: 180 }),
  /estreita/,
)
assert.throws(
  () =>
    folioUnits(
      score,
      style,
      'marca',
      { widthMm: 120, heightMm: 180 },
      [],
      [{ note: 0, color: '#000000', shape: { type: 'text', text: 'Fora', at: [10000, 0] } }],
    ),
  /ultrapassa/,
)
// A posição vertical do segundo canto é independente da margem horizontal.
// Uma referência à direita deve manter x mesmo quando o canto desce na página.
const short = {
  ...score,
  groups: score.groups.slice(
    0,
    score.groups.findIndex((g) => g.symbols.some((s) => s.kind === 'break')) + 1,
  ),
}
const second = paginate(
  [short, short],
  style,
  { ...printDefaults(style), numbered: false },
  new Set(),
).pages[0].fragments[1]
assert(second)
const original = layout(short, style, false, printDefaults(style))
assert.equal(second.sheet.margin, original.margin)
assert(second.sheet.headings[0].y > original.headings[0].y)

assert.throws(
  () =>
    folioUnits(score, style, 'ancora', { widthMm: 120, heightMm: 180 }, [
      { ...blocks[0], before: 99999 },
    ]),
  /bloco editorial/,
)
console.log(
  'HTML de ensaio e PDF vetorial de referência em ' + dir + '; comparação de motores pendente.',
)
