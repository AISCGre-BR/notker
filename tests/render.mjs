// Compara o renderizador em Rust com a exportação do editor. Os dois SVGs são
// reduzidos às primitivas desenhadas, em coordenadas absolutas.
// Uso: npm run test:render [-- arquivo.gabc ...]
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { availableParallelism } from 'node:os'
import { promisify } from 'node:util'
import { build } from 'vite'
import { h } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { load } from '../wasm/notker-render.js'

const dir = 'target/render'
mkdirSync(dir, { recursive: true })
const folders = ['tests/visual/scores/', 'tests/dominus-dixit/', 'examples/']
const files = process.argv.slice(2)
if (!files.length) {
  files.push('tests/textos-longos.gabc', 'tests/elisoes.gabc', 'tests/claves.gabc')
  for (const folder of folders)
    files.push(
      ...readdirSync(folder)
        .filter((f) => f.endsWith('.gabc'))
        .map((f) => folder + f),
    )
}

const run = promisify(execFile)
async function prepare() {
  const cargo = (...args) => run('cargo', args, { maxBuffer: 1 << 28 })
  await cargo('build', '-q', '-p', 'notker-render')
  await cargo(
    'build',
    '-q',
    '-p',
    'notker-wasm',
    '--profile',
    'wasm',
    '--target',
    'wasm32-unknown-unknown',
  )
  const example = ['-p', 'notker-desktop', '--example', 'visual']
  const { stdout } = await cargo('run', '-q', ...example, '--', ...files)
  return stdout
    .trim()
    .split('\n')
    .map((line) => JSON.parse(line))
}
const [pages] = await Promise.all([
  prepare(),
  build({
    logLevel: 'error',
    build: {
      outDir: dir + '/bundle',
      lib: { entry: 'tests/visual/entry.ts', formats: ['es'], fileName: () => 'sheet.mjs' },
      rollupOptions: { external: ['vue'] },
    },
  }),
])

// O layout do editor mede o texto com o canvas. Aqui, ele lê a mesma tabela do Rust.
const fonts = {}
let current
for (const line of readFileSync('render/data/text-metrics.txt', 'utf8').trimEnd().split('\n')) {
  const [a, b, c] = line.split('\t')
  if (b === undefined) current = fonts[a.slice(1)] = { widths: new Map(), kerning: new Map() }
  else if (c === undefined) for (const char of b) current.widths.set(char, Number(a))
  else for (const left of a) for (const right of c) current.kerning.set(left + right, Number(b))
}
const context = {
  font: '',
  measureText(text) {
    const font = fonts[/"([^"]+)"/.exec(this.font)[1]]
    let width = 0
    let previous = ''
    for (const char of text.replace(/[\u0300-\u036f]/g, '')) {
      width +=
        font.widths.get(char) ??
        fonts['*'].widths.get(char) ??
        fonts.Junicode.widths.get(char) ??
        500
      width += font.kerning.get(previous + char) ?? 0
      previous = char
    }
    return { width }
  },
}
globalThis.document = { createElement: () => ({ getContext: () => context }) }
const { printable, defaults } = await import('../target/render/bundle/sheet.mjs')

const entities = { amp: '&', lt: '<', gt: '>', quot: '"', '#39': "'" }
const decode = (text) => text.replace(/&(amp|lt|gt|quot|#39);/g, (_, name) => entities[name])
const inherited = [
  'fill',
  'color',
  'font-family',
  'font-size',
  'font-style',
  'font-weight',
  'text-anchor',
]
function primitives(svg, musicFont) {
  const ops = []
  let stack = [{ sx: 1, sy: 1, tx: 0, ty: 0, fill: 'currentColor' }]
  let hidden = 0
  const source = svg.replace(/<!--.*?-->/gs, '').replace(/<style[^>]*>.*?<\/style>/gs, '')
  for (const [, close, tag, attributes, single, text] of source.matchAll(
    /<(\/?)([\w:]+)((?:\s+[\w:-]+(?:="[^"]*")?)*)\s*(\/?)>|([^<]+)/g,
  )) {
    const parent = stack.at(-1)
    if (text !== undefined) {
      const content = decode(text).replace(/\s+/g, '')
      if (content && !hidden)
        ops.push({ ...parent.draw, tag: parent.tag === 'tspan' ? 'text' : parent.tag, content })
      continue
    }
    if (close) {
      stack.pop()
      if (hidden) hidden--
      continue
    }
    const a = Object.fromEntries(
      [...attributes.matchAll(/([\w:-]+)="([^"]*)"/g)].map(([, k, v]) => [k, decode(v)]),
    )
    const node = { ...parent, tag }
    for (const key of inherited) if (a[key] !== undefined) node[key] = a[key]
    if (/\bgreciliae\b/.test(a.class ?? '')) {
      node['font-family'] = musicFont
      node.fill = a.stroke ? a.fill : 'currentColor'
    }
    for (const [, kind, args] of (a.transform ?? '').matchAll(/(\w+)\(([^)]*)\)/g)) {
      const [x, y = kind === 'scale' ? x : 0] = args.split(/[ ,]+/).map(Number)
      if (kind === 'translate') {
        node.tx += x * node.sx
        node.ty += y * node.sy
      } else {
        node.sx *= x
        node.sy *= y
      }
    }
    const color = (c) => (c === 'currentColor' ? node.color : c)
    const px = (v) => Number(v ?? 0) * node.sx + node.tx
    const py = (v) => Number(v ?? 0) * node.sy + node.ty
    const base = { sx: node.sx, sy: node.sy }
    if (tag === 'text') node.draw = { ...base, x: px(a.x), y: py(a.y) }
    if (tag === 'text' || tag === 'tspan')
      node.draw = {
        ...node.draw,
        fill: color(node.fill),
        family: node['font-family']?.match(/[^"',]+/)[0],
        size: Number(node['font-size']),
        style: node['font-style'] ?? '',
        weight: node['font-weight'] ?? '',
        anchor: node['text-anchor'] ?? '',
        underline: a['text-decoration'] ?? '',
        stroke: color(a.stroke) ?? '',
        outline: Number(a['stroke-width'] ?? 0),
      }
    if (tag === 'title') node.draw = {}
    if (tag === 'line' || tag === 'path' || tag === 'circle') {
      const op = { tag, ...base, stroke: color(a.stroke), width: Number(a['stroke-width'] ?? 0) }
      if (tag === 'line')
        Object.assign(op, { x1: px(a.x1), x2: px(a.x2), y1: py(a.y1), y2: py(a.y2) })
      if (tag === 'circle') Object.assign(op, { x: px(a.cx), y: py(a.cy), r: Number(a.r) })
      if (tag === 'path')
        Object.assign(op, {
          x: node.tx,
          y: node.ty,
          // Um comando repetido pode ser omitido no SVG.
          commands: a.d.replace(/[^A-Za-z]+/g, '').replace(/CC+/g, 'C'),
          points: a.d.match(/-?[\d.]+(?:e-?\d+)?/g).map(Number),
        })
      if (!hidden) ops.push(op)
    }
    if (tag === 'svg')
      ops.push({ tag, height: Number(a.height), box: a.viewBox.split(' ').map(Number) })
    if (single) continue
    if (hidden || a.visibility === 'hidden') hidden++
    stack.push(node)
  }
  // O editor escreve " · Punctum" quando não há clave. O Rust omite o separador.
  for (const op of ops) if (op.tag === 'title') op.content = op.content.replace(/^·/, '')
  return ops
}

// As coordenadas têm três casas decimais e a escala horizontal tem seis.
function same(a, b) {
  if (typeof a === 'number') return Math.abs(a - b) < 0.01 || (a !== a && b !== b)
  if (Array.isArray(a)) return a.length === b?.length && a.every((v, i) => same(v, b[i]))
  if (a && typeof a === 'object')
    return (
      !!b && [...new Set([...Object.keys(a), ...Object.keys(b)])].every((k) => same(a[k], b[k]))
    )
  return a === b
}

const styles = {
  padrão: {},
  folgado: {
    scale: 150,
    initialLines: '2',
    centering: 'firstletter',
    lyricTie: 'overtie',
    lastLine: 'justify',
    title: true,
    mode: 'upper',
    syllableGap: 170,
    wordGap: 140,
    neumeGap: 180,
    barGap: 150,
    staffWeight: 150,
    textFont: 'TeX Gyre Pagella',
    titleFont: 'TeX Gyre Termes',
    initialFont: 'Latin Modern Caps',
    modeFont: 'Latin Modern Sans',
    nabcMode: 'below',
    gallAlignment: 'neume',
    nabcSize: 150,
    titleSize: 170,
    titleColor: '#204060',
    subtitleFont: 'Latin Modern Sans',
    subtitleSize: 130,
    subtitleColor: '#604020',
    commentaryFont: 'Latin Modern Caps',
    commentarySize: 80,
    commentaryColor: '#405020',
    aboveFont: 'TeX Gyre Termes',
    aboveSize: 160,
    aboveColor: '#206040',
    symbolColor: '#e5352c',
  },
  compacto: {
    scale: 65,
    margin: 60,
    initialLines: '0',
    centering: 'syllable',
    lyricTie: 'doubletie',
    lastLine: 'short',
    textSize: 130,
    textGap: 70,
    systemGap: 180,
    syllableGap: 50,
    wordGap: 60,
    neumeGap: 60,
    barGap: 50,
    hyphenThreshold: 180,
    musicFont: 'gregorio-op',
    staffColor: '#dc3520',
    musicColor: '#123456',
    textColor: '#500080',
    rubricColor: '#c06000',
    title: true,
    titleSize: 60,
    modeSize: 140,
    modeColor: '#205080',
    initialColor: '#107030',
    nabcMode: 'triplex',
    nabcTop: 'gregall',
    laonAlignment: 'neume',
    firstNabc: 'grelaon',
  },
  parcial: {
    staff: false,
    notes: false,
    clef: false,
    custos: false,
    mode: 'hidden',
    nabcMode: 'hidden',
    initialSize: 140,
  },
  // Valores que só se alcançam digitando.
  extremo: { scale: 210, margin: 20, initialSize: 300, textSize: 60, aboveSize: 250, titleSize: 30, title: true },
  apertado: { scale: 400, margin: 300, initialSize: 400 },
  vaticano: {
    ...Object.fromEntries(
      ['text', 'title', 'subtitle', 'commentary', 'above', 'initial', 'mode'].map((k) => [k + 'Font', 'Crimson Pro']),
    ),
    aboveColor: '#ec008c',
    mode: 'upper',
    title: true,
  },
}

const wasm = await load(readFileSync('target/wasm32-unknown-unknown/wasm/notker_wasm.wasm'))
const failures = []
let compared = 0
async function check(file, page, name) {
  const settings = styles[name]
  const style = { ...defaults, ...settings }
  const flags = Object.entries(settings).flatMap(([key, value]) => ['--set', key + '=' + value])
  const { stdout } = await run('target/debug/notker-render', [file, ...flags], {
    maxBuffer: 1 << 26,
  })
  const actual = stdout.trimEnd()
  assert.doesNotMatch(actual, /NaN|inf/, file)
  assert.equal(wasm.renderSync(readFileSync(file, 'utf8'), settings), actual, 'WASM · ' + file)
  // As fontes embutidas ocupam megabytes e não entram na comparação.
  const { type, props } = await printable(page, style)
  const sheet = h(type, { ...props, exportFont: 'data:,', exportTextFont: '' })
  const html = await renderToString(sheet)
  const reference = html.slice(html.indexOf('<svg'), html.lastIndexOf('</svg>') + 6)
  const [a, b] = [reference, actual].map((svg) => primitives(svg, style.musicFont))
  const at = a.findIndex((op, i) => !same(op, b[i]))
  compared += a.length
  if (at < 0 && a.length === b.length) return
  const id = file.replace(/\W+/g, '-') + '-' + name
  writeFileSync(`${dir}/${id}-editor.svg`, reference)
  writeFileSync(`${dir}/${id}-rust.svg`, actual)
  failures.push({ file, name, count: [a.length, b.length], at, editor: a[at], rust: b[at] })
}
const jobs = files.flatMap((file, i) => Object.keys(styles).map((name) => [file, pages[i], name]))
const total = jobs.length
await Promise.all(
  Array.from({ length: Math.min(8, availableParallelism()) }, async () => {
    while (jobs.length) await check(...jobs.shift())
  }),
)
for (const failure of failures.slice(0, 12)) console.dir(failure, { depth: 4, breakLength: 160 })
assert.equal(failures.length, 0, `${failures.length} de ${total} desenhos diferentes`)
console.log(`${total} desenhos iguais aos do editor (${compared} primitivas), também em WASM.`)
