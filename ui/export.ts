import { h, render } from 'vue'
import Sheet from './Sheet.vue'
import type { MaestroDraft } from './maestro'
import { fontRoles } from './fonts'
import { fontData } from './fontData'
import { defaults, type Engraving } from './engraving'
import { hasChords, type Score } from './model'
import { nabcFonts, nabcPlacement } from './nabc'
import { t } from './i18n'

export async function printable(
  score: Score,
  engraving: Engraving = defaults,
  marks: MaestroDraft[] = [],
) {
  const { above, below } = nabcPlacement(nabcFonts(score, engraving), engraving)
  const layers = [above, below].filter((font) => font !== undefined)
  const names = [
    ...new Set([
      ...fontRoles.map(([key]) => engraving[key]),
      ...(engraving.chords && hasChords(score) ? ['TeX Gyre Pagella'] : []),
      ...layers,
    ]),
  ]
  const [exportFont, ...texts] = await Promise.all([
    fontData(engraving.musicFont),
    ...names.map(fontData),
  ])
  return h(Sheet, {
    score,
    maestro: marks,
    selected: -1,
    zoom: 100,
    inspect: false,
    engraving,
    exportFont,
    exportTextFont: names
      .map(
        (name, index) =>
          `@font-face{font-family:"${name}";src:url(${texts[index]}) format('${layers.some((f) => f === name) ? 'truetype' : 'opentype'}')}`,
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

function svgData(svg: SVGSVGElement) {
  const source = new XMLSerializer().serializeToString(svg)
  return base64(new Blob([source], { type: 'image/svg+xml' }))
}

async function pngData(svg: SVGSVGElement) {
  const canvas = document.createElement('canvas')
  canvas.width = svg.width.baseVal.value * 2
  canvas.height = Math.round(svg.height.baseVal.value * 2)
  const ctx = canvas.getContext('2d')
  if (!ctx) throw new Error(t('Não foi possível criar a imagem. Tente exportar em SVG.'))
  const image = new Image()
  image.src = 'data:image/svg+xml;base64,' + (await svgData(svg))
  await image.decode()
  ctx.drawImage(image, 0, 0, canvas.width, canvas.height)
  const png = canvas.toDataURL('image/png').split(',')[1]
  if (!png) throw new Error(t('Imagem grande demais. Tente exportar em SVG.'))
  return png
}

export async function exportData(
  score: Score,
  extension: 'svg' | 'png',
  engraving: Engraving,
  marks: MaestroDraft[] = [],
) {
  const host = document.createElement('div')
  render(await printable(score, engraving, marks), host)
  try {
    const svg = host.querySelector('svg')!
    return await (extension === 'svg' ? svgData(svg) : pngData(svg))
  } finally {
    render(null, host)
  }
}
