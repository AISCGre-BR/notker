// Carrega o renderizador e devolve funções que trabalham com textos comuns.
//
//   import { load } from './notker-render.js'
//   const notker = await load('./notker_wasm.wasm', { fonts: './fonts/' })
//   element.innerHTML = await notker.render(gabc, { scale: 120 })
//
// `source` pode ser uma URL, uma Response ou os bytes do módulo.
export async function load(source, { fonts } = {}) {
  let bytes = source
  if (typeof source === 'string' || source instanceof URL) bytes = await fetch(source)
  if (typeof Response !== 'undefined' && bytes instanceof Response) {
    if (!bytes.ok) throw new Error('Não foi possível carregar ' + bytes.url)
    bytes = await bytes.arrayBuffer()
  }
  const { instance } = await WebAssembly.instantiate(bytes)
  const { memory, notker_alloc, notker_free, notker_render } = instance.exports
  const loaded = new Map()

  function call(score, options) {
    const lines = Object.entries(options).map(([key, value]) => {
      if (/[\r\n]/.test(String(value))) throw new Error(key + ': valor inválido')
      return key + '=' + value
    })
    const args = [score, lines.join('\n')].map((text) => {
      const data = new TextEncoder().encode(text)
      const at = notker_alloc(data.length)
      new Uint8Array(memory.buffer, at, data.length).set(data)
      return [at, data.length]
    })
    const at = notker_render(...args.flat())
    for (const arg of args) notker_free(...arg)
    // A memória pode ter crescido, então leia o buffer de novo.
    const view = new DataView(memory.buffer)
    const length = view.getUint32(at, true)
    const failed = view.getUint8(at + 4)
    const text = new TextDecoder().decode(new Uint8Array(memory.buffer, at + 5, length - 5))
    notker_free(at, length)
    if (failed) throw new Error(text)
    return text
  }

  // Fontes de que a peça precisa, como { family, file }.
  function requiredFonts(score, options = {}) {
    return call(score, { ...options, listFonts: true })
      .split('\n')
      .map((line) => line.split('\t'))
      .map(([family, file]) => ({ family, file }))
  }

  function loadFont({ family, file }) {
    if (!loaded.has(family)) {
      const url = new URL(file, new URL(fonts, document.baseURI))
      const face = new FontFace(family, `url("${url}")`)
      document.fonts.add(face)
      const ready = face.load().catch((error) => {
        loaded.delete(family)
        document.fonts.delete(face)
        throw error
      })
      loaded.set(family, ready)
    }
    return loaded.get(family)
  }

  return {
    requiredFonts,
    renderSync: (score, options = {}) => call(score, options),
    // Com `fonts`, espera as fontes necessárias antes de entregar o SVG.
    async render(score, options = {}) {
      const svg = call(score, options)
      if (fonts) await Promise.all(requiredFonts(score, options).map(loadFont))
      return svg
    },
  }
}
