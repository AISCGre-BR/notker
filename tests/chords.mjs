import assert from 'node:assert/strict'
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { resolve } from 'node:path'
import { renderToString } from 'vue/server-renderer'
import { prepare } from './print-render.mjs'

const dir = 'target/test-chords'
mkdirSync(dir, { recursive: true })
const source = dir + '/partitura.gabc'
writeFileSync(source, String.raw`name: Teste de cifras;
%%
(c4) A<alt>\NotkerCifra{C♯m7/G♯} Solo</alt>(g)
be<alt>\NotkerCifra{G7(♭9)}</alt>(h) ce<alt>\NotkerCifra{B♭maj7}</alt>(i) de(g[alt:\NotkerCifra{E♭7$(♭9$)/B♭} Tutti]/h[alt:Final]/i) (::)
`)
const { scores: [score], defaults, layout, printable, paginate, printDefaults, render, vectorPdf, latexSource, run, parse } = await prepare(dir, [source])
const visible = { ...defaults, initialLines: '0', chordColor: '#1253ab', chordSize: 125 }
const hidden = { ...visible, chords: false }
const entries = style => layout(score, style).systems.flatMap(r=>r.columns.flatMap(c=>c.above))
assert.deepEqual(entries(visible).map(a=>a.text), ['C♯m7/G♯', 'Solo', 'G7(♭9)', 'B♭maj7', 'E♭7(♭9)/B♭', 'Tutti', 'Final'])
assert.deepEqual(entries(hidden).map(a=>a.text), ['Solo', 'Tutti', 'Final'])
const melisma = entries(visible).slice(-3)
assert.deepEqual(melisma.map(a => a.note), [4, 4, 5])
assert(melisma[0].x < melisma[1].x && melisma[1].x < melisma[2].x)
assert.equal(melisma[0].chord, true)
assert.equal(melisma[0].color, visible.chordColor)
assert(latexSource({ ...score, groups: score.groups.filter(g => !g.chord) }, visible).includes('\\usepackage{notker}'))
assert(entries(visible)[0].x < entries(visible)[1].x)
assert.equal(entries(visible)[0].color, visible.chordColor)
const cache = resolve(dir, 'tex-cache')
mkdirSync(cache, { recursive: true })
const tex = (cmd,args) => execFileSync(cmd,args,{cwd:dir,encoding:'utf8',env:{...process.env,TEXMFCACHE:cache,TEXMFVAR:cache},stdio:['ignore','pipe','inherit']})
copyFileSync('latex/notker.sty', dir + '/notker.sty')
tex('gregorio',['-o','partitura.gtex','partitura.gabc'])
// A ordem do texto e das notas no Gregorio deve coincidir com a projeção do editor.
const gtex = readFileSync(dir + '/partitura.gtex', 'utf8')
const events = [...gtex.matchAll(/\\Gre(Glyph|SetTextAboveLines)\{([^\n]+)/g)]
assert.deepEqual(events.slice(-5).map(m => m[1]), [
  'Glyph', 'SetTextAboveLines', 'Glyph', 'SetTextAboveLines', 'Glyph',
])
assert(events.at(-4)[2].includes('E♭7(♭9)/B♭') && events.at(-2)[2].includes('Final'))
for (const [name, style] of [['visible', visible], ['hidden', hidden]]) {
  const svg = await renderToString(await printable(score, style))
  writeFileSync(dir + '/' + name + '.svg', svg)
  const painted = [...svg.matchAll(/<text[^>]*class="above-annotation"[^>]*>([\s\S]*?)<\/text>/g)].map(m=>m[1]).join(' ')
  assert(!painted.includes('NotkerCifra'))
  assert.equal(painted.includes('C♯m7/G♯'), style.chords)
  assert.equal(painted.includes('E♭7(♭9)/B♭'), style.chords)
  assert(painted.includes('Tutti') && painted.includes('Final'))
  const paper = printDefaults(style)
  const pages = paginate([score], style, paper, new Set()).pages
  const roots = await Promise.all(pages.map(p=>render(p,style)))
  writeFileSync(dir + '/' + name + '.pdf', new Uint8Array(await (await vectorPdf(roots,paper.width,paper.height,style.musicFont)).arrayBuffer()))
  writeFileSync(dir + '/main.tex', latexSource(score,style))
  for (let n=0;n<2;n++) {
    try { tex('lualatex',['-halt-on-error','-interaction=batchmode','-jobname=gregorio-'+name,'main.tex']) }
    catch (err) { console.error(readFileSync(dir+'/gregorio-'+name+'.log','utf8').slice(-4000)); throw err }
  }
  for (const file of [name, 'gregorio-'+name]) {
    const extracted = tex('pdftotext',['-layout',file+'.pdf','-'])
    assert(extracted.includes('Solo'), file)
    for (const chord of ['C♯m7/G♯','G7(♭9)','B♭maj7','E♭7(♭9)/B♭']) assert.equal(extracted.includes(chord),style.chords,file+' '+chord+' '+extracted)
  }
}
const modern = run('cargo',['run','-q','--locked','--offline','-p','notker-render','--',source,'--modern','treble8','--transpose','2'])
assert(modern.includes('D♯m7/A♯'))
assert(modern.includes('data-chord-note="4"'))
assert(modern.includes('F7(♭9)/C') && modern.includes('Tutti') && modern.includes('Final'))
writeFileSync(dir+'/modern.pdf',new Uint8Array(await (await vectorPdf([parse(modern)],210,297,'')).arrayBuffer()))
assert(tex('pdftotext',['modern.pdf','-']).includes('D♯m7/A♯'))
console.log('Cifras: SVG, PDF quadrado e moderno, transposição e GregorioTeX conferidos.')
