import assert from 'node:assert/strict'
import { rmSync, mkdirSync, copyFileSync, writeFileSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { execFileSync } from 'node:child_process'
import { prepare } from '../print-render.mjs'

const dir = 'target/dominus-dixit'
const names = ['aleluia', 'introito']
const files = names.map((name) => 'tests/dominus-dixit/' + name + '.gabc')
const { scores, defaults, printDefaults, paginate, render, vectorPdf, latexSource } = await prepare(
  dir,
  files,
)
const paper = { ...printDefaults(defaults), numbered: false }
const cache = resolve(dir, 'tex-cache')
mkdirSync(cache, { recursive: true })
for (const [i, score] of scores.entries()) {
  const name = names[i],
    cwd = dir + '/' + name
  mkdirSync(cwd, { recursive: true })
  copyFileSync(files[i], cwd + '/partitura.gabc')
  const { pages } = paginate([score], defaults, paper, new Set())
  const roots = await Promise.all(pages.map((p) => render(p, defaults)))
  const pdf = await vectorPdf(roots, paper.width, paper.height, defaults.musicFont)
  writeFileSync(cwd + '/notker.pdf', new Uint8Array(await pdf.arrayBuffer()))
  const rows = pages.flatMap((p) => p.fragments.flatMap((f) => f.sheet.systems))
  if (name === 'aleluia') {
    for (const row of rows) {
      assert.equal(row.below, 0)
      for (const column of row.columns)
        for (const item of column.runs) {
          assert.equal(item.font, 'gregall')
          assert(item.y + item.run.bottom < 0)
        }
    }
  }
  const notes = rows.flatMap((r) =>
    r.columns.flatMap((c) =>
      c.glyphs.filter((g) => g.symbol.kind === 'note').map((g) => g.symbol.index),
    ),
  )
  const fields = score.groups.flatMap((g) => g.segments.flatMap((s) => s.fields))
  const runs = rows.flatMap((row) => row.columns.flatMap((c) => c.runs))
  assert.deepEqual(
    notes,
    Array.from({ length: i === 0 ? 182 : 105 }, (_, j) => j),
  )
  assert.deepEqual(
    runs.map((r) => r.source),
    fields,
  )
  const info = {
    notes: notes.length,
    fields: fields.length,
    missing: runs.flatMap((r) => r.run.unsupported),
    rows: rows.map((r) => ({
      text: r.columns
        .map((c) => c.lyric)
        .filter(Boolean)
        .join(' '),
      y: r.y,
      stretch: r.stretch,
      groups: r.columns.map((c) => c.index),
    })),
  }
  writeFileSync(cwd + '/notker.json', JSON.stringify(info, null, 2))
  console.log(name, JSON.stringify({ ...info, rows: info.rows.map((r) => r.text) }))
  const run = (cmd, args) =>
    execFileSync(cmd, args, {
      cwd,
      env: { ...process.env, TEXMFCACHE: cache, TEXMFVAR: cache },
      stdio: ['ignore', 'inherit', 'inherit'],
    })
  assert.deepEqual(info.missing, [])
  assert.equal(fields.length, name === 'aleluia' ? 49 : 0)
  // O PDF de LuaTeX nem sempre mapeia os glifos gregall de volta para Unicode.
  // Leia os códigos na caixa que será enviada para a página.
  copyFileSync('tests/dominus-dixit/glyphs.lua', cwd + '/glyphs.lua')
  rmSync(cwd + '/gregall.json', { force: true })
  const begin = '\\begin{document}'
  writeFileSync(
    cwd + '/gregorio.tex',
    latexSource(score, defaults).replace(begin, begin + '\\directlua{dofile("glyphs.lua")}'),
  )
  run('gregorio', ['-o', 'partitura.gtex', 'partitura.gabc'])
  const greg = readFileSync(cwd + '/partitura.gtex', 'utf8')
  assert.deepEqual(
    Array.from(greg.matchAll(/\\GreNABCNeumes\{1\}\{([^}]*)\}/g), (m) => m[1]),
    fields,
  )
  for (let pass = 0; pass < 2; pass++)
    run('lualatex', ['-halt-on-error', '-interaction=batchmode', 'gregorio.tex'])
  for (const engine of ['gregorio', 'notker'])
    run('pdftoppm', ['-png', '-singlefile', '-r', '152.4', engine + '.pdf', engine])
}
execFileSync('python3', ['-B', 'tests/dominus-dixit/compare.py'], {
  stdio: ['ignore', 'inherit', 'inherit'],
})
