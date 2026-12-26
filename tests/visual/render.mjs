import assert from 'node:assert/strict'
import { build } from 'vite'
import { renderToString } from 'vue/server-renderer'
import { readFileSync, writeFileSync } from 'node:fs'

const dir = 'target/visual'
await build({
  logLevel: 'error',
  build: {
    outDir: dir + '/bundle',
    lib: { entry: 'tests/visual/entry.ts', formats: ['es'], fileName: () => 'sheet.mjs' },
    rollupOptions: { external: ['vue'] },
  },
})
// Use as métricas do FreeType para o único canvas usado pelo layout no Node.
const widths = JSON.parse(readFileSync(dir + '/widths.json'))
const measureText = (text) => ({ width: Array.from(text).reduce((sum, c) => sum + widths[c], 0) })
globalThis.document = { createElement: () => ({ getContext: () => ({ measureText }) }) }
const {
  printable,
  latexSource,
  pixelBases,
  musicFonts,
  layout,
  lineGap,
  defaults,
  sliders,
  slotsFor,
  snap,
  noteY,
  positions,
  lyricFields,
  distribute,
} = await import('../../target/visual/bundle/sheet.mjs')
async function renderSvg(score, style) {
  const html = await renderToString(printable(score, style))
  const svg = html
    .slice(html.indexOf('<svg'), html.lastIndexOf('</svg>') + 6)
    .replace(/ data-v-[a-f0-9]+(?=[ >])/g, '')
    .replace(/<!--.*?-->/gs, '')
  assert.doesNotMatch(svg, /NaN|Infinity|foreignObject|class="(?:hit|clef-hit|break-marker)"/)
  assert.match(svg, /data:font\/ttf;base64,/)
  assert.match(svg, /data:font\/otf;base64,/)
  return svg
}

function checkLayout(score, style) {
  const sheet = layout(score, style)
  assert.equal(sheet.bottom, (score.lines - 1) * lineGap)
  const notes = sheet.systems.flatMap((row) =>
    row.columns.flatMap((col) =>
      col.glyphs.filter((g) => g.symbol.kind === 'note').map((g) => g.symbol.index),
    ),
  )
  assert.deepEqual(
    notes,
    score.groups.flatMap((group) =>
      group.symbols.filter((s) => s.kind === 'note').map((s) => s.index),
    ),
  )
  for (const row of sheet.systems) {
    assert.ok(row.stretch > 0 && row.stretch <= 1)
    let textEnd = row.left
    let musicEnd = row.left
    for (const col of row.columns) {
      assert.ok(col.x - col.musicLeft * row.stretch >= musicEnd - 1e-6)
      musicEnd = col.x + col.musicRight * row.stretch
      if (col.lyric) {
        assert.ok(
          col.x - col.textLeft * row.stretch >= textEnd - 1e-6,
          score.title + ' · ' + col.lyric,
        )
        textEnd = col.x + col.textRight * row.stretch
      }
    }
    assert.ok(musicEnd <= row.right + 1e-6)
    assert.ok(textEnd <= sheet.width - sheet.margin + 1e-6)
  }
  return sheet
}

function checkClefAtWrap(score) {
  const note = score.groups.flatMap((g) => g.symbols).find((s) => s.kind === 'note')
  const clef = { kind: 'clef', key: 'f', line: 3, flat: false }
  const group = (lyric, ...symbols) => ({ lyric, symbols, joined: false, comments: [] })
  const groups = [
    group('A'.repeat(200), { ...note, index: 0 }),
    group('B', clef, { ...note, index: 1 }),
    group('', { kind: 'break' }),
    group('A', { ...note, index: 2 }),
  ]
  const { systems } = layout({ ...score, groups })
  assert.equal(systems.length, 3)
  assert.equal(systems[1].clef, clef)
  assert.equal(systems[1].clefGroup, 1)
  assert.deepEqual(
    systems[1].columns[0].glyphs.map((g) => g.symbol.kind),
    ['note'],
  )
  assert.equal(systems[2].clef, clef)
  assert.equal(systems[2].clefGroup, undefined)
}

function checkSignsAndCustodes(score) {
  const group = (lyric, ...symbols) => ({ lyric, symbols, joined: false, comments: [] })
  const original = score.groups.flatMap((g) => g.symbols).find((s) => s.kind === 'note')
  const note = (position, index, marks = {}) => ({
    ...original,
    position,
    index,
    glyph: null,
    mora: 0,
    dots: [],
    vertical: false,
    horizontal: false,
    episemas: [],
    ...marks,
  })
  const c = { kind: 'clef', key: 'c', line: 4, flat: false }
  const f = { ...c, key: 'f', line: 3 }
  const first = group('A', c, note('g', 0))
  const last = group('B', f, note('g', 1))
  const rows = (middle, style = defaults) =>
    checkLayout({ ...score, groups: [first, group('', ...middle), last] }, style).systems
  const br = { kind: 'break', ragged: false, custos: null }
  const automatic = { kind: 'custos', suppressed: false, pitch: null }
  // g na clave de fá na terceira linha corresponde a l na clave de dó na quarta.
  const expected = noteY('l', 4)
  assert.equal(rows([br])[0].custos, expected)
  assert.equal(rows([{ ...br, custos: false }])[0].custos, undefined)
  assert.equal(rows([{ ...br, custos: true }], { ...defaults, custos: false })[0].custos, expected)
  assert.equal(rows([{ ...automatic, suppressed: true }, br])[0].custos, undefined)
  const cues = (middle) =>
    rows(middle).flatMap((r) =>
      r.columns.flatMap((col) =>
        col.glyphs.flatMap((g) => (g.custos === undefined ? [] : [g.custos])),
      ),
    )
  assert.deepEqual(cues([]), [expected])
  assert.deepEqual(cues([automatic]), [expected])
  assert.deepEqual(cues([{ ...automatic, suppressed: true }]), [])
  assert.deepEqual(cues([{ ...automatic, pitch: 'h' }]), [noteY('h', 4)])
  const marked = group(
    'A',
    c,
    note('g', 0),
    note('h', 1),
    note('g', 2, { horizontal: true, episemas: ['', '', ''] }),
    note('h', 3, { mora: 1, dots: [1], vertical: true, ictus: -1 }),
  )
  const [a, b, d, end] = checkLayout({ ...score, groups: [marked] }, defaults).systems[0].columns[0]
    .glyphs
  for (const [prev, next] of [
    [a, b],
    [b, d],
  ]) {
    assert.equal(prev.y + prev.strokes[0].y, next.y + next.strokes[0].y)
    assert.ok(Math.abs(prev.x + prev.strokes[0].end - next.x - next.strokes[0].start) < 1e-6)
  }
  assert.deepEqual(end.dots, [lineGap / 2])
  assert.equal(end.vertical, -lineGap / 2)
}

function checkInsertion(score) {
  const original = JSON.stringify(score)
  for (const lines of [2, 3, 4, 5]) {
    const empty = { ...score, lines, groups: [] }
    const [row] = layout(empty, defaults, true).systems
    const slots = slotsFor(row)
    assert.equal(slots.length, 1)
    assert.equal(slots[0].anchor, null)
    const at = (x, y) => snap(row, slots, lines, x, row.y + y, 'virga')
    for (const position of positions.slice(0, 2 * lines + 5)) {
      const y = noteY(position, lines)
      const hit = at(row.right, y + lineGap / 5)
      assert.equal(hit.slot.position, position)
      assert.equal(hit.y, row.y + y)
    }
    assert.equal(at(row.left - 1, 0), undefined)
    assert.equal(at(row.left, -2 * lineGap), undefined)
    assert.equal(at(row.left, (lines + 1) * lineGap), undefined)
    assert.deepEqual(empty.groups, [])
  }

  const row = layout(score, defaults, true).systems.find((r) =>
    r.columns.some((col) => col.glyphs.length === 2 && col.glyphs[0].stacked),
  )
  const pes = row.columns.find((col) => col.glyphs.length === 2 && col.glyphs[0].stacked)
  const slots = slotsFor(row)
  const onPes = slots.filter((s) => s.group === pes.index)
  const first = pes.glyphs[0].symbol.index
  assert.deepEqual(
    onPes.map((s) => [s.anchor, s.after]),
    [
      [first, false],
      [first, true],
      [first + 1, true],
    ],
  )
  const hit = snap(row, slots, score.lines, pes.x, row.y + lineGap / 2, 'virga')
  assert.deepEqual(hit.slot, {
    group: pes.index,
    anchor: first,
    after: true,
    shape: 'virga',
    position: 'i',
  })
  assert.equal(JSON.stringify(score), original)
}

function checkLyrics() {
  const group = (lyric, kind, joined = false) => ({
    lyric,
    joined,
    symbols: kind ? [{ kind }] : [],
  })
  const groups = [
    group('', 'clef'),
    group('Ky', 'note'),
    group('ri', 'note', true),
    group('*', 'division'),
    group('', 'note'),
    group('', 'division'),
    group('', null),
  ]
  const fields = lyricFields(groups)
  assert.deepEqual(
    fields.map((f) => f.group),
    [1, 2, 3, 4, 6],
  )
  const before = JSON.stringify(fields)
  const passage = distribute('rí-e  _', fields, 1)
  assert.equal(passage.error, '')
  assert.deepEqual(passage.changes, [
    { group: 2, lyric: 'rí', joined: true },
    { group: 4, lyric: 'e', joined: true },
    { group: 6, lyric: '', joined: false },
  ])
  for (const invalid of ['Do-mi-nus', 'A--ve', '(g)', 'a%']) {
    assert.ok(distribute(invalid, fields, 3).error)
  }
  assert.equal(JSON.stringify(fields), before)
}

function checkLatex(score) {
  const normal = latexSource(score, defaults)
  assert.ok(normal.includes('margin=20mm'))
  assert.ok(normal.includes('\\gresetgregoriofont{greciliae}'))
  assert.ok(!normal.includes(score.title))

  const custom = latexSource(
    { ...score, title: 'A & B #1' },
    {
      ...defaults,
      title: true,
      titleFont: 'TeX Gyre Termes',
      textFont: 'TeX Gyre Pagella',
      initialFont: 'Latin Modern Caps',
      modeFont: 'Latin Modern Sans',
      musicFont: 'gregorio-op',
      scale: 110,
      margin: 90,
      staffWeight: 125,
      staffColor: '#dc3520',
      musicColor: '#123456',
      initialColor: '#107030',
      textColor: '#500080',
      rubricColor: '#c06000',
      initialLines: '2',
      mode: 'upper',
      centering: 'firstletter',
      lastLine: 'short',
      syllableGap: 115,
      wordGap: 90,
      neumeGap: 130,
      barGap: 110,
    },
  )
  assert.doesNotMatch(custom, /undefined|NaN|Infinity/)
  for (const part of [
    'A \\& B \\#1',
    'margin=18mm',
    '\\setmainfont{TeX Gyre Pagella}',
    '\\NotkerInitial{Latin Modern Roman Caps}',
    '\\NotkerTitle{TeX Gyre Termes}',
    '\\NotkerMode{Latin Modern Sans}',
    '\\gresetgregoriofont[op]{gregorio}',
    '\\grechangestaffsize{19}',
    '\\grechangestafflinethickness{24}',
    '\\gresetinitiallines{2}',
    '\\gresetlyriccentering{firstletter}',
    '\\gresetmodenumbersystem{roman-majuscule}',
    '\\gresetlastline{trimmed}',
    '{nkStaff}{HTML}{dc3520}',
    '{intersyllablespacenotes}{10000}{11500}',
    '{interwordspacetext}{10000}{9000}',
    '{interelementspace}{10000}{13000}',
    '{bar@finalis}{10000}{11000}',
  ])
    assert.ok(custom.includes(part), part)
  writeFileSync(dir + '/custom.tex', custom)

  const hidden = latexSource(score, {
    ...defaults,
    staff: false,
    notes: false,
    clef: false,
    custos: false,
    mode: 'hidden',
  })
  for (const part of [
    '\\gresetlines{invisible}',
    '\\gresetnotes{invisible}',
    '\\gresetnotes{phantom}',
    '\\gresetclef{invisible}',
    '\\greseteolcustos{manual}',
    '\\renewcommand{\\GreMode}',
  ])
    assert.ok(hidden.includes(part), part)
}

checkLyrics()
const scores = JSON.parse(readFileSync(dir + '/pages.json'))
checkLatex(scores['132'])
checkClefAtWrap(scores['132'])
checkSignsAndCustodes(scores['132'])
checkInsertion(scores['132'])
assert.equal(pixelBases(defaults, 4).scale, 920 / 74)
for (const musicFont of musicFonts) {
  const svg = await renderSvg(scores['132'], {
    ...defaults,
    musicFont,
    title: true,
    titleFont: 'TeX Gyre Pagella',
    initialFont: 'Latin Modern Caps',
    modeFont: 'Latin Modern Sans',
    textFont: 'TeX Gyre Termes',
  })
  assert.ok(svg.includes('font-family:' + musicFont + ';'))
  assert.equal(svg.match(/data:font\/otf;base64,/g).length, 5)
  assert.equal(svg.match(/data:font\/ttf;base64,/g).length, 1)
}
for (const [id, score] of Object.entries(scores)) {
  const original = JSON.stringify(score)
  const normal = checkLayout(score, defaults)
  const big = checkLayout(score, {
    ...defaults,
    scale: 150,
    initialLines: '2',
    centering: 'firstletter',
  })
  assert.ok(Math.abs(big.width * 1.5 - normal.width) < 1e-6)
  if (big.systems.length > 1) assert.equal(big.systems[0].left, big.systems[1].left)
  for (const bound of [2, 3]) {
    const limits = Object.fromEntries(sliders.map((slider) => [slider[0], slider[bound]]))
    checkLayout(score, { ...defaults, ...limits, lastLine: 'justify' })
  }

  const custom = {
    ...defaults,
    title: true,
    staffColor: '#e5352c',
    musicColor: '#123456',
    clef: false,
    custos: false,
    mode: 'hidden',
    initialLines: '0',
    lastLine: 'short',
    centering: 'syllable',
  }
  const alternate = await renderSvg(score, custom)
  assert.match(alternate, /stroke="#e5352c"/)
  assert.match(alternate, /color="#123456"/)
  assert.match(alternate, /data-box="Cabeçalho"/)
  assert.doesNotMatch(alternate, /data-box="(Clave|Custos|Inicial|Modo)"/)
  const svg = await renderSvg(score, defaults)
  assert.equal(JSON.stringify(score), original)
  writeFileSync(`${dir}/${id}-notker.svg`, svg)
}
