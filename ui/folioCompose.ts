/** Monta o documento de impressão do folheto. O HTML do projeto é lido em um
 * documento inerte, filtrado por uma lista permitida e nunca entra no DOM da
 * interface. A música vem da mesma gravura da impressão. */
import { h, render } from 'vue'
import type { BookletEntry } from './booklet'
import type { Engraving } from './engraving'
import { fontData } from './fontData'
import { fontRoles } from './fonts'
import { folioUnits, type FolioUnit } from './folio'
import FolioMusic from './FolioMusic.vue'
import { readFolioChant } from './folioMarkup'
import { hasChords, type Score } from './model'
import { nabcFonts, nabcPlacement } from './nabc'

export type Folio = {
  html: string
  css: string
  paper: 'A4' | 'A5'
  margin: number
  assets?: Record<string, string>
}

export const paperSize = { A4: [210, 297], A5: [148, 210] } as const

const tags = new Set(
  'h1 h2 h3 h4 h5 h6 p div section span br hr strong b em i u small sup sub ul ol li table thead tbody tr td th blockquote header footer img notker-chant'.split(
    ' ',
  ),
)
const attributes = new Set(['class', 'id', 'style', 'lang', 'colspan', 'rowspan'])

export function chantName(score: Score) {
  return score.headers?.find(([name]) => name === 'name')?.[1].trim() ?? ''
}

const escape = (text: string) =>
  text.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!)

const chant = (ref: string, name: string) =>
  // O comentário identifica o canto para quem lê o código; o ID é o que vale.
  (name ? `<!-- ${name.replace(/--+|>/g, ' ')} -->\n` : '') +
  `<notker-chant ref="${escape(ref)}"></notker-chant>`

export function chantDirective(score: Score, id: string) {
  return chant(id, chantName(score))
}

export function defaultFolio(scores: Score[], ids: string[] = []): Folio {
  const chants = scores
    .map((score, i) => chant(ids[i] ?? String(i + 1), chantName(score)))
    .join('\n')
  return {
    html: `<h1>Celebração</h1>\n<p class="rubrica">Todos se levantam.</p>\n${chants}\n`,
    css: 'h1 {\n  text-align: center;\n}\n\n.rubrica {\n  color: #a42028;\n  break-after: avoid;\n}\n\n.nova-pagina {\n  break-before: page;\n}\n',
    paper: 'A5',
    margin: 14,
  }
}

/** ID do canto; nome e número continuam aceitos em folhetos antigos. */
function resolve(ref: string, scores: Score[], ids: string[]) {
  if (ids.includes(ref)) return ids.indexOf(ref)
  const found = scores.flatMap((score, i) => (chantName(score) === ref ? [i] : []))
  if (found.length > 1)
    throw new Error(`Há mais de um canto chamado “${ref}”. Use o número dele no projeto.`)
  if (found.length) return found[0]
  const index = /^[1-9][0-9]*$/.test(ref) ? Number(ref) - 1 : -1
  if (!scores[index]) throw new Error(`Não há canto “${ref}” no projeto.`)
  return index
}

export function checkCss(css: string) {
  const forbidden = css
    .replace(/\/\*[\s\S]*?\*\//g, ' ')
    .match(/@import|url\s*\(|image-set|expression\s*\(|\\|<|\bcolumns\s*:|\bcolumn-(count|width)\b/i)
  if (forbidden)
    throw new Error(
      `CSS não aceito no folheto: ${forbidden[0]}. Recursos externos e múltiplas colunas ainda não são aceitos.`,
    )
}

function check(element: Element, assets: Record<string, string>) {
  if (!tags.has(element.localName))
    throw new Error(`Elemento não aceito no folheto: <${element.localName}>.`)
  if (element.localName === 'notker-chant') return
  for (const attribute of Array.from(element.attributes)) {
    if (element.localName === 'img' && ['src', 'alt', 'width'].includes(attribute.name)) continue
    if (!attributes.has(attribute.name))
      throw new Error(`Atributo não aceito em <${element.localName}>: ${attribute.name}.`)
    if (attribute.name === 'style') checkCss(attribute.value)
  }
  if (element.localName === 'img') {
    // Somente imagens do projeto. O endereço é trocado pelos bytes delas.
    const name = element.getAttribute('src') ?? ''
    if (!Object.hasOwn(assets, name))
      throw new Error(`Imagem “${name}” não está nos arquivos do projeto.`)
    element.setAttribute('src', assets[name])
  }
}

function svg(unit: FolioUnit, engraving: Engraving) {
  if (unit.kind === 'editorial') {
    const { block } = unit
    return block.kind === 'text'
      ? `<p class="bloco" style="white-space:pre-wrap">${escape(block.text)}</p>`
      : `<p class="bloco" style="text-align:center"><img src="${escape(block.src)}" alt="${escape(block.name)}" style="width:${block.percentage}%"></p>`
  }
  if (unit.kind === 'html') return ''
  const box = document.createElement('div')
  render(h(FolioMusic, { fragment: unit, engraving }), box)
  const html = box.innerHTML.replace(/ data-v-[a-f0-9]+(="")?(?=[ >/])/g, '')
  render(null, box)
  return html
}

async function fontCss(scores: Score[], engraving: Engraving) {
  const names = new Set<string>([engraving.musicFont, ...fontRoles.map(([key]) => engraving[key])])
  for (const score of scores) {
    const { above, below } = nabcPlacement(nabcFonts(score, engraving), engraving)
    for (const font of [above, below]) if (font) names.add(font)
    if (engraving.chords && hasChords(score)) names.add('TeX Gyre Pagella')
  }
  const faces = await Promise.all(
    [...names].map(
      async (name) => `@font-face{font-family:"${name}";src:url(${await fontData(name)})}`,
    ),
  )
  return faces.join('\n')
}

export async function composeFolio(
  folio: Folio,
  scores: Score[],
  booklet: readonly BookletEntry[],
  engraving: Engraving,
  ids: string[] = [],
) {
  checkCss(folio.css)
  const template = document.createElement('template')
  template.innerHTML = folio.html
  const [width, height] = paperSize[folio.paper]
  const space = { widthMm: width - 2 * folio.margin, heightMm: height - 2 * folio.margin - 1 }
  const elements = Array.from(template.content.querySelectorAll('*'))
  for (const element of elements) {
    if (element.parentElement?.closest('notker-chant'))
      throw new Error('Inserções dentro do canto ainda não são aceitas no app.')
    check(element, folio.assets ?? {})
  }
  const used: Score[] = []
  const music: [Element, string][] = []
  for (const [position, element] of elements.entries()) {
    if (element.localName !== 'notker-chant') continue
    // O nome do canto pode ter acentos e espaços, que a diretiva não aceita.
    const ref = element.getAttribute('ref')?.trim()
    if (!ref) throw new Error('Informe o canto em ref="…".')
    const index = resolve(ref, scores, ids)
    const directive = element.cloneNode(true) as Element
    directive.setAttribute('ref', 'canto')
    readFolioChant(directive)
    const entry = booklet[index]
    if (entry && !entry.active)
      throw new Error(`Revise o conteúdo entre pautas de “${ref}” antes de compor.`)
    const units = folioUnits(
      scores[index],
      engraving,
      'c' + position,
      space,
      entry?.blocks ?? [],
    )
    used.push(scores[index])
    music.push([element, units.map((unit) => svg(unit, engraving)).join('\n')])
  }
  // Comentários do autor saem antes de criar os marcadores dos cantos.
  const comments = document.createTreeWalker(template.content, NodeFilter.SHOW_COMMENT)
  const found: Node[] = []
  while (comments.nextNode()) found.push(comments.currentNode)
  for (const node of found) node.parentNode?.removeChild(node)
  for (const [i, [element]] of music.entries())
    element.replaceWith(document.createComment('canto-' + i))
  let body = template.innerHTML
  for (const [i, [, drawing]] of music.entries())
    body = body.replace('<!--canto-' + i + '-->', () => drawing)
  return `<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; font-src data:; img-src data:; base-uri 'none'; form-action 'none'">
<style>
${await fontCss(used, engraving)}
*{box-sizing:border-box}
html{font-family:"${engraving.textFont}",serif;color:#202020}
body{margin:0;width:${space.widthMm}mm;font-size:11pt;line-height:1.35}
img{max-width:100%}
.folio-music{display:block;break-inside:avoid;page-break-inside:avoid;margin-bottom:1mm}
.sheet{display:block;margin:0;box-shadow:none;background:transparent}
.greciliae{font-family:var(--music-font,"${engraving.musicFont}");font-weight:normal;fill:currentColor}
</style>
<style>
${folio.css}
</style></head><body>${body}</body></html>`
}
