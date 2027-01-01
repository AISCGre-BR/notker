// Verifica o build de produção, depois de npm run build. Os módulos de fontes
// autocontidas precisam estar no pacote, mas não no grafo inicial preloaded.
import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { gzipSync } from 'node:zlib'

const html = readFileSync('dist/index.html', 'utf8')
const scripts = [...html.matchAll(/<script\b[^>]*\bsrc="([^"]+\.js)"[^>]*>/g)].map((m) => m[1])
const preload = [...html.matchAll(/<link\b[^>]*>/g)]
  .filter(([tag]) => /rel="modulepreload"/.test(tag))
  .map(([tag]) => tag.match(/href="([^"]+)"/)?.[1])
  .filter(Boolean)
assert(scripts.length, 'Nenhum script no build de produção')
const initial = new Set([...scripts, ...preload].map((url) => url.replace(/^\//, '')))
const audioPayload = /data:audio\/[^;,]+;base64,[A-Za-z0-9+/=]{1000}/
const payload = /data:font\/[^;,]+;base64,[A-Za-z0-9+/=]{1000}/
let bytes = 0,
  gzip = 0
for (const path of initial) {
  const data = readFileSync(join('dist', path))
  assert(!payload.test(data.toString()), 'Fonte de exportação carregada na inicialização: ' + path)
  assert(!audioPayload.test(data.toString()), 'Amostras de áudio carregadas na inicialização: ' + path)
  bytes += data.length
  gzip += gzipSync(data).length
}
const local = readdirSync('dist/assets').filter(
  (name) => name.endsWith('.js') && payload.test(readFileSync(join('dist/assets', name), 'utf8')),
)
const audioModules = readdirSync('dist/assets').filter(
  name => name.endsWith('.js') && audioPayload.test(readFileSync(join('dist/assets', name), 'utf8')),
)
assert.equal(audioModules.length, 0, 'O player estável não deve empacotar as amostras experimentais')
const bundled = readdirSync('ui/fonts').filter((name) => /\.(otf|ttf)$/.test(name))
assert.equal(local.length, bundled.length, 'Cada fonte deve ter um módulo local sob demanda')
console.log(
  JSON.stringify({
    initialJsBytes: bytes,
    initialJsGzipBytes: gzip,
    lazyFontModules: local.length,
  }),
)
