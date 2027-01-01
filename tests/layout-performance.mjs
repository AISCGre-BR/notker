// Diagramação incremental: exercícios originais projetados pelo Rust e
// partituras de regressão do repositório. O canvas é simulado, sem WebView.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { mkdirSync, readdirSync, writeFileSync } from 'node:fs'
import { promisify } from 'node:util'
import { performance } from 'node:perf_hooks'
import { build } from 'vite'

const dir = 'target/performance/layout'
mkdirSync(dir, { recursive: true })
const sources = [false, true].map((triplex) => {
  const file = dir + (triplex ? '/triplex.gabc' : '/longa.gabc')
  writeFileSync(
    file,
    'name: Exercício original;\n' +
      (triplex ? 'nabc-lines: 2;\n' : '') +
      '%%\n(c4) ' +
      (triplex ? 'A(gh|pe|pe) la(ih|cl|cl) ' : 'A(gh) la(ih) ').repeat(300) +
      '(::)\n',
  )
  return file
})
for (const folder of ['examples', 'tests/visual/scores', 'tests/dominus-dixit'])
  sources.push(
    ...readdirSync(folder)
      .filter((f) => f.endsWith('.gabc'))
      .map((f) => folder + '/' + f),
  )
sources.push('tests/textos-longos.gabc')
const [{ stdout }] = await Promise.all([
  promisify(execFile)(
    'cargo',
    [
      'run',
      '-q',
      '--release',
      '--locked',
      '--offline',
      '-p',
      'notker-desktop',
      '--example',
      'visual',
      '--',
      ...sources,
    ],
    { maxBuffer: 32 * 1024 * 1024 },
  ),
  build({
    logLevel: 'error',
    build: {
      outDir: dir + '/bundle',
      lib: { entry: 'tests/layout-performance.ts', formats: ['es'], fileName: () => 'layout.mjs' },
    },
  }),
])
const scores = stdout.trim().split('\n').map(JSON.parse)
let widthFactor = 1
const fonts = []
globalThis.document = {
  fonts,
  createElement: () => ({
    getContext: () => ({ measureText: (text) => ({ width: text.length * 500 * widthFactor }) }),
  }),
}
const { layout, createLayoutCache, defaults } =
  await import('../target/performance/layout/bundle/layout.mjs')
const clone = structuredClone
const note = (group) => group.symbols.find((s) => s.kind === 'note')
const explicit = (custos = null) => ({ kind: 'break', ragged: false, custos })
const reindex = (score) => {
  let index = 0
  for (const group of score.groups) {
    let first = index
    for (const segment of group.segments ?? []) {
      segment.first = first
      first += segment.count
    }
    for (const s of group.symbols) if (s.kind === 'note') s.index = index++
  }
}
let checks = 0
function compare(cache, score, label, opts = {}) {
  const args = [score, opts.style, opts.inserting, opts.paper, opts.tool, opts.forced]
  const actual = layout(...args, cache)
  const expected = layout(...args)
  try {
    assert.deepEqual(actual, expected)
  } catch (e) {
    console.error(label, cache.stats, e.message.slice(0, 4000))
    throw new Error('Diagramação incremental diverge: ' + label)
  }
  // Identidade importa: o editor procura barras, quebras e símbolos na
  // revisão atual, que chega como novos objetos a cada chamada ao Rust.
  const symbols = new Set(score.groups.flatMap((g) => g.symbols))
  for (const row of actual.systems) {
    if (row.forced) assert(symbols.has(row.forced), label + ': quebra da revisão antiga')
    for (const col of row.columns)
      for (const g of col.glyphs)
        assert(
          score.groups[col.index].symbols.includes(g.symbol),
          label + ': símbolo da revisão antiga',
        )
  }
  checks++
  return actual
}
for (const [i, base] of scores.slice(0, 2).entries()) {
  const cache = createLayoutCache()
  const initial = compare(cache, base, 'inicial')
  const frozen = JSON.stringify(initial)
  let score = clone(base)
  note(score.groups[300]).vertical = true
  compare(cache, score, 'sinal vertical no meio')
  assert(cache.stats.groupsComputed <= 3)
  assert(
    cache.stats.prefixReused > 0 && cache.stats.suffixReused > 0,
    'deve convergir em pautas automáticas',
  )
  assert(cache.stats.groupsVisited < score.groups.length / 3)
  assert.equal(JSON.stringify(initial), frozen, 'a revisão anterior não pode mudar')
  // Uma quebra diferente pode propagar-se até a última pauta. O cache
  // de grupos continua útil, mesmo quando não há convergência.
  score = clone(score)
  score.groups[300].lyric += ' extraordinariamente comprida'
  compare(cache, score, 'refluxo por alteração de largura')
  assert(cache.stats.groupsReused > 0)
  const cascaded = clone(score)
  cascaded.groups[300].lyric = 'A'
  cascaded.groups[300].symbols[0].position = 'l'
  compare(cache, cascaded, 'retorno de largura e mudança de altura')

  // A quebra imediatamente ANTES de <nlba> é determinada pela largura da
  // região inteira, inclusive se a edição estiver várias sílabas adiante.
  // Monte uma região que caiba, mas não junto do que já estava na pauta.
  const natural = layout(base)
  const naturalStart = natural.systems[4].columns[0].index
  const zone = clone(base)
  const zoneStart = naturalStart - 5
  const zoneEnd = zoneStart + 11
  zone.groups[zoneStart].layoutControls = ['<nlba>']
  zone.groups[zoneEnd].layoutControls = ['</nlba>']
  zone.groups[zoneStart + 6].lyric += ' muitíssimo extensa'
  const zoneCache = createLayoutCache()
  compare(zoneCache, zone, 'quebra antes de zona protegida')
  const shorter = clone(zone)
  shorter.groups[zoneStart + 6].lyric = base.groups[zoneStart + 6].lyric
  compare(zoneCache, shorter, 'recuo da quebra antes de zona protegida')
  compare(zoneCache, clone(zone), 'restaurar zona protegida')

  // A primeira nota de uma pauta pode alterar o custos da pauta anterior,
  // embora sua geometria tenha sido reaproveitada.
  const beforeCustos = layout(cascaded)
  const row = beforeCustos.systems[Math.floor(beforeCustos.systems.length / 2)]
  const first = row.columns.find((c) => note(cascaded.groups[c.index]))
  const changed = clone(cascaded)
  const n = note(changed.groups[first.index])
  n.position = n.position === 'm' ? 'g' : 'm'
  compare(cache, changed, 'custos para trás')

  // Fronteiras de contexto: arcos que cruzam pautas, formatação aberta,
  // tradução centralizada, zona protegida, claves e quebras explícitas.
  const rich = clone(changed)
  for (let j = 70; j < 590; j += 70)
    rich.groups[j].symbols.push(explicit(j % 140 === 0 ? false : null))
  rich.groups[120].lyric = '<b>' + rich.groups[120].lyric
  rich.groups[480].lyric += '</b>'
  rich.groups[165].layoutControls = ['<nlba>']
  rich.groups[205].layoutControls = ['</nlba>']
  rich.groups[325].lyric += '[Tradução longa]'
  rich.groups[345].lyric += '[/]'
  rich.groups[250].symbols.unshift({ kind: 'clef', key: 'f', line: 3, flat: true })
  note(rich.groups[110]).bracket = '[ocba:0{]'
  note(rich.groups[460]).bracket = '[ocba:1}]'
  rich.groups[390].symbols.push({ kind: 'custos', pitch: null, suppressed: false })
  rich.groups[420].comments.push('Comentário')
  compare(cache, rich, 'contextos ricos')
  let revision = clone(rich)
  revision.groups[330].lyric += ' maior'
  compare(cache, revision, 'tradução protegida')
  assert(cache.stats.prefixReused > 0 && cache.stats.suffixReused > 0)
  revision = clone(revision)
  revision.groups[180].lyric += ' região protegida'
  compare(cache, revision, 'região sem quebras')
  revision = clone(revision)
  note(revision.groups[110]).bracket = '[ob:0{]'
  compare(cache, revision, 'alterar arco que cruza pautas')
  revision = clone(revision)
  revision.groups[120].lyric = revision.groups[120].lyric.replace('<b>', '<i>')
  compare(cache, revision, 'alterar marcação aberta')
  revision = clone(revision)
  revision.groups[250].symbols[0].line = 2
  compare(cache, revision, 'alterar clave')
  revision = clone(revision)
  revision.groups.splice(280, 0, clone(revision.groups[281]))
  reindex(revision)
  compare(cache, revision, 'inserção com renumeração')
  revision = clone(revision)
  revision.groups.splice(270, 3)
  reindex(revision)
  compare(cache, revision, 'exclusão com renumeração')
  compare(cache, clone(rich), 'desfazer')
  compare(cache, clone(revision), 'refazer')
  const options = [
    { style: { ...defaults, initialLines: '3' } },
    { style: { ...defaults, custos: false, lastLine: 'short' } },
    { style: { ...defaults, nabcMode: 'above', firstNabc: 'grelaon' } },
    { paper: { width: 148, margin: 10 }, inserting: true },
    { forced: new Set([140, 270]), tool: { code: 'pe', font: 'gregall', split: false } },
  ]
  for (const opt of options) {
    compare(cache, clone(rich), 'configuração global', opt)
    const edit = clone(rich)
    note(edit.groups[300]).vertical = true
    compare(cache, edit, 'edição sob configuração global', opt)
  }
  // Métricas mudam após carregar/adicionar uma fonte, mesmo com o mesmo
  // documento e estilo; nenhuma pauta medida com fallback pode sobreviver.
  compare(cache, clone(rich), 'antes de registrar fonte')
  fonts.push({ status: 'loaded' })
  widthFactor = 1.13
  compare(cache, clone(rich), 'depois de registrar fonte')
  assert.equal(cache.stats.prefixReused + cache.stats.suffixReused, 0)
  fonts.pop()
  widthFactor = 1
  compare(cache, clone(rich), 'restaurar métricas')

  // Edições determinísticas repetidas, alternando contextos, para detectar
  // checkpoints obsoletos que só aparecem depois de várias revisões.
  let random = clone(base)
  compare(cache, random, 'sequência de revisões')
  for (let j = 0; j < 20; j++) {
    random = clone(random)
    const index = 10 + ((j * 173 + 91) % 570)
    const group = random.groups[index]
    switch (j % 5) {
      case 0:
        group.lyric += ' palavra'
        break
      case 1:
        note(group).position = 'l'
        break
      case 2:
        group.symbols.push(explicit())
        break
      case 3:
        group.joined = !group.joined
        break
      case 4:
        group.symbols.unshift({ kind: 'clef', key: 'c', line: 3, flat: false })
        break
    }
    compare(cache, random, 'sequência ' + j)
  }
  // Benchmarks de cálculo isolado; criamos a projeção clone fora do relógio,
  // e cada método recebe uma identidade nova, como no IPC real.
  for (const scenario of ['local', 'refluxo']) {
    const benchCache = createLayoutCache()
    layout(base, undefined, false, undefined, undefined, undefined, benchCache)
    const full = [],
      incremental = []
    for (let j = 0; j < 15; j++) {
      const edit = clone(base)
      if (scenario === 'local') note(edit.groups[300]).vertical = j % 2 === 0
      else edit.groups[300].lyric += j % 2 === 0 ? ' extraordinariamente comprida' : ''
      const other = clone(edit)
      const measure = (score, cache) => {
        const start = performance.now()
        layout(score, undefined, false, undefined, undefined, undefined, cache)
        return performance.now() - start
      }
      // Alterne a ordem para diminuir viés de aquecimento.
      if (j % 2) {
        incremental.push(measure(edit, benchCache))
        full.push(measure(other))
      } else {
        full.push(measure(other))
        incremental.push(measure(edit, benchCache))
      }
    }
    const median = (values) =>
      +values
        .slice(3)
        .sort((a, b) => a - b)[6]
        .toFixed(2)
    console.log(
      JSON.stringify({
        case: i ? 'triplex' : 'quadrada',
        scenario,
        notes: 1200,
        fullMs: median(full),
        incrementalMs: median(incremental),
        ...benchCache.stats,
      }),
    )
  }
}

// Exercite também os casos históricos com largura menor, para que a
// convergência seja testada mesmo nos exemplos curtos.
for (let i = 2; i < scores.length; i++) {
  const base = scores[i]
  const cache = createLayoutCache()
  const opts = {
    style: { ...defaults, scale: 160, initialLines: '0' },
    paper: { width: 148, margin: 10 },
  }
  compare(cache, base, sources[i], opts)
  const candidates = base.groups.map((g, j) => (note(g) ? j : -1)).filter((j) => j >= 0)
  const indices =
    candidates.length > 12
      ? [candidates[1], candidates[Math.floor(candidates.length / 2)], candidates.at(-2)]
      : candidates
  let revision = base
  for (const index of indices) {
    revision = clone(revision)
    revision.groups[index].lyric += ' extensa'
    note(revision.groups[index]).vertical = !note(revision.groups[index]).vertical
    compare(cache, revision, sources[i] + ' edição ' + index, opts)
  }
  compare(cache, clone(base), sources[i] + ' desfazer', opts)
}
console.log(checks + ' comparações exatas com diagramação integral e identidades da revisão atual.')
