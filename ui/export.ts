import { h, render } from 'vue'
import Sheet from './Sheet.vue'
import { fontPath, fontRoles } from './fonts'
import { defaults, type Engraving } from './engraving'
import type { Score } from './model'
import { nabcFonts, nabcPlacement } from './nabc'
import { imagePdf } from './pdf'

export const files = import.meta.glob<string>('./fonts/*.{otf,ttf}', {
  eager: true,
  import: 'default',
  query: '?inline',
})
export function printable(score: Score, engraving: Engraving = defaults) {
  const { above, below } = nabcPlacement(nabcFonts(score, engraving), engraving)
  const layers = [above, below].filter((font) => font !== undefined)
  return h(Sheet, {
    score,
    selected: -1,
    zoom: 100,
    inspect: false,
    engraving,
    exportFont: files[fontPath(engraving.musicFont)],
    exportTextFont: [...new Set([...fontRoles.map(([key]) => engraving[key]), ...layers])]
      .map(
        (name) =>
          `@font-face{font-family:"${name}";src:url(${files[fontPath(name)]}) format('${layers.some((f) => f === name) ? 'truetype' : 'opentype'}')}`,
      )
      .join('\n'),
  })
}

export function base64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onerror = () => reject(reader.error)
    reader.onload = () => resolve(String(reader.result).split(',')[1])
    reader.readAsDataURL(blob)
  })
}

export async function exportData(
  score: Score,
  extension: 'svg' | 'png' | 'pdf',
  engraving: Engraving,
) {
  const host = document.createElement('div')
  render(printable(score, engraving), host)
  const svg = host.querySelector('svg')!
  const width = svg.width.baseVal.value
  const height = svg.height.baseVal.value
  const source = new XMLSerializer().serializeToString(svg)
  render(null, host)
  const data = await base64(new Blob([source], { type: 'image/svg+xml' }))
  if (extension === 'svg') return data

  const image = new Image()
  image.src = 'data:image/svg+xml;base64,' + data
  await image.decode()
  const canvas = document.createElement('canvas')
  canvas.width = width * 2
  canvas.height = height * 2
  const ctx = canvas.getContext('2d')
  if (!ctx) throw new Error('Não foi possível criar a imagem. Tente exportar em SVG.')
  ctx.drawImage(image, 0, 0, canvas.width, canvas.height)
  if (extension === 'png') {
    const png = canvas.toDataURL('image/png').split(',')[1]
    if (!png) throw new Error('Imagem grande demais. Tente exportar em SVG.')
    return png
  }
  return base64(await imagePdf(ctx.getImageData(0, 0, canvas.width, canvas.height)))
}
