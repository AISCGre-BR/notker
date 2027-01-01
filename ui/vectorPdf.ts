import { PdfWriter } from './pdf'
import { hex, pdfFont } from './pdfFont'
import { pdfFontData, knownFont } from './fontData'

// Subconjunto gerado por PrintPage, Sheet e render/src/modern.rs. Não interpreta SVG de arquivos externos.
type Drawing = { tag: string; attrs: Record<string, string>; children: (string | Drawing)[] }
export function drawing(el: Element): Drawing {
  const children: (string | Drawing)[] = []
  for (const child of el.childNodes) {
    if (child.nodeType === 1) children.push(drawing(child as Element))
    if (child.nodeType === 3) children.push(child.textContent ?? '')
  }
  return {
    tag: el.localName,
    attrs: Object.fromEntries(Array.from(el.attributes, (a) => [a.name, a.value])),
    children,
  }
}
function num(n: number) {
  if (!Number.isFinite(n)) throw new Error('Dimensões inválidas no PDF.')
  return n.toFixed(7).replace(/\.?0+$/, '')
}
function color(value: string) {
  if (!/^#[a-f0-9]{6}$/i.test(value)) throw new Error('Cor inválida no PDF.')
  return [1, 3, 5].map((i) => num(parseInt(value.slice(i, i + 2), 16) / 255)).join(' ')
}
function transform(value: string) {
  return Array.from(value.matchAll(/(translate|scale)\(([^)]+)\)/g), ([, op, params]) => {
    const [a, b] = params.trim().split(/[ ,]+/).map(Number)
    return op === 'translate'
      ? `1 0 0 1 ${num(a)} ${num(b ?? 0)} cm`
      : `${num(a)} 0 0 ${num(b ?? a)} 0 0 cm`
  }).join('\n')
}
function circle(x: number, y: number, r: number) {
  const k = 0.55228475 * r
  const points = [
    [r, -k, k, -r, 0, -r],
    [-k, -r, -r, -k, -r, 0],
    [-r, k, -k, r, 0, r],
    [k, r, r, k, r, 0],
  ]
  return (
    `${num(x + r)} ${num(y)} m ` +
    points.map((p) => p.map((v, i) => num(v + (i % 2 ? y : x))).join(' ') + ' c').join(' ') +
    ' f'
  )
}
function bars(d: string) {
  if (d.includes('C')) {
    const [start, ...curves] = d.slice(1).split('C')
    const coords = (part: string) =>
      part
        .split(' ')
        .map((v) => num(+v))
        .join(' ')
    return coords(start) + ' m ' + curves.map((c) => coords(c) + ' c').join(' ')
  }
  return Array.from(
    d.matchAll(/M([^ ]+) ([^Vv]+)([Vv])([^M]+)/g),
    ([, x, y, op, h]) => `${num(+x)} ${num(+y)} m ${num(+x)} ${num(op === 'v' ? +y + +h : +h)} l`,
  ).join(' ')
}

/** Contorno com M, L, C e Z absolutos e um espaço entre os números. */
function outline(d: string) {
  return Array.from(d.matchAll(/([MLCZ])([^MLCZ]*)/g), ([, op, params]) => {
    if (op === 'Z') return 'h'
    const values = params.trim().split(/[ ,]+/).map((n) => num(+n))
    return values.join(' ') + { M: ' m', L: ' l', C: ' c' }[op]
  }).join(' ')
}

type Style = { family: string; size: number; anchor: string; color: string; fill: string }
export async function vectorPdf(pages: Drawing[], widthMM: number, heightMM: number, musicFont: string, optimize = true) {
  if (!pages.length) throw new Error('Sem páginas para exportar.')
  // Descubra as famílias realmente presentes antes de calcular os avanços e
  // os índices dos glifos. As duas fontes de fallback continuam disponíveis.
  const familyOf = (attrs: Drawing['attrs'], parent: string, music: boolean) =>
    music ? musicFont : (attrs['font-family']?.split(',')[0].replace(/["']/g, '') ?? parent)
  const required = new Set(['Junicode', 'TeX Gyre Termes'])
  function collectFonts(node: Drawing, parent: string) {
    const { attrs, tag } = node
    if (attrs.visibility === 'hidden' || tag === 'title') return
    const family = familyOf(attrs, parent, !!attrs.class?.split(/\s+/).includes('greciliae'))
    if (tag === 'text') {
      if (knownFont(family)) required.add(family)
    } else if (tag === 'svg' || tag === 'g') {
      for (const child of node.children)
        if (typeof child !== 'string') collectFonts(child, family)
    }
  }
  for (const page of pages) collectFonts(page, 'Latin Modern Roman')
  await Promise.all([...required].map(pdfFontData))
  const pdf = new PdfWriter()
  const fonts = new Map<string, ReturnType<typeof pdfFont>>()
  const images = new Map<string, { name: string; ref: string }>()
  function jpeg(src: string) {
    const existing = images.get(src)
    if (existing) return existing
    if (!src.startsWith('data:image/jpeg;base64,')) throw new Error('Imagem incompatível no PDF.')
    const bytes = Uint8Array.from(atob(src.slice('data:image/jpeg;base64,'.length)), c => c.charCodeAt(0))
    if (bytes[0] !== 255 || bytes[1] !== 216) throw new Error('JPEG inválido.')
    let width = 0, height = 0, components = 0
    for (let i = 2; i + 8 < bytes.length;) {
      if (bytes[i++] !== 255) break
      while (bytes[i] === 255) i++
      const marker = bytes[i++]
      if (marker === 0xda || marker === 0xd9) break
      const length = (bytes[i] << 8) | bytes[i + 1]
      if (length < 2 || i + length > bytes.length) break
      if (marker === 0xc0 || marker === 0xc1 || marker === 0xc2) {
        height = (bytes[i + 3] << 8) | bytes[i + 4]
        width = (bytes[i + 5] << 8) | bytes[i + 6]
        components = bytes[i + 7]
        break
      }
      i += length
    }
    if (!width || !height || ![1, 3].includes(components)) throw new Error('JPEG inválido.')
    const name = 'Im' + (images.size + 1)
    const ref = pdf.stream(new Blob([bytes]), '/Type /XObject /Subtype /Image /Filter /DCTDecode' +
      ' /Width ' + width + ' /Height ' + height + ' /BitsPerComponent 8 /ColorSpace ' + (components === 1 ? '/DeviceGray' : '/DeviceRGB'))
    const image = { name, ref }; images.set(src, image); return image
  }
  function font(name: string) {
    if (!fonts.has(name)) fonts.set(name, pdfFont(name, 'F' + (fonts.size + 1)))
    return fonts.get(name)!
  }
  function text(node: Drawing, style: Style) {
    const runs: {
      font: string
      fill: string
      hex: string
      width: number
      size: number
      italic: boolean
      bold: boolean
      underline: boolean
    }[] = []
    let width = 0
    // O SVG descarta os espaços externos, inclusive o recuo após um tspan
    // condicional. Contá-los deslocaria a sílaba em relação ao neuma e ao hífen.
    for (const [i, part] of node.children.entries()) {
      let content = typeof part === 'string' ? part : part.children.join('')
      content = content.normalize('NFC').replace(/[\t\n\r ]+/g, ' ')
      if (i === 0) content = content.replace(/^ /, '')
      if (i === node.children.length - 1) content = content.replace(/ $/, '')
      const attrs = typeof part === 'string' ? {} : part.attrs
      const fill = attrs.fill ?? style.fill
      const size = Number(attrs['font-size'] ?? style.size)
      const italic = attrs['font-style'] === 'italic',
        bold = attrs['font-weight'] === 'bold',
        underline = attrs['text-decoration'] === 'underline'
      for (const c of content) {
        let face = font(style.family)
        let glyph = face.glyph(c)
        if (!glyph && style.family !== musicFont) {
          face = font('Junicode')
          glyph = face.glyph(c)
        }
        // A Crimson Pro não tem o asterisco litúrgico ∗. A Termes tem as larguras da
        // Liberation Serif, que o mostra na tela.
        if (!glyph) {
          face = font('TeX Gyre Termes')
          glyph = face.glyph(c)
        }
        if (!glyph)
          throw new Error(
            `O PDF não encontrou o caractere “${c}” na fonte ${style.family}. Tente Imprimir.`,
          )
        let run = runs.at(-1)
        if (
          !run ||
          run.font !== face.resource ||
          run.fill !== fill ||
          run.size !== size ||
          run.bold !== bold ||
          run.italic !== italic ||
          run.underline !== underline
        ) {
          run = { font: face.resource, fill, width: 0, hex: '', size, italic, bold, underline }
          runs.push(run)
        }
        run.hex += hex(glyph.id)
        const advance = (glyph.width * size) / 1000
        run.width += advance
        width += advance
      }
    }
    let x =
      Number(node.attrs.x ?? 0) -
      width * (style.anchor === 'middle' ? 0.5 : style.anchor === 'end' ? 1 : 0)
    const y = Number(node.attrs.y ?? 0)
    // Uma nota vazada tem contorno na cor da música e interior branco.
    const outline = node.attrs.stroke === 'currentColor' ? style.color : node.attrs.stroke
    return runs
      .map((run) => {
        const ink = color(run.fill)
        const lineY = num(y + run.size * 0.14)
        const rule = run.underline
          ? `${num(run.size * 0.05)} w ${num(x)} ${lineY} m ${num(x + run.width)} ${lineY} l S`
          : ''
        const output = `q ${ink} rg ${outline ? color(outline) : ink} RG ${num(Number(node.attrs['stroke-width'] ?? run.size * 0.032))} w ${outline ? '1 j ' : ''}BT ${run.bold || outline ? 2 : 0} Tr /${run.font} ${num(run.size)} Tf 1 0 ${run.italic ? 0.22 : 0} -1 ${num(x)} ${num(y)} Tm <${run.hex}> Tj ET ${rule} Q`
        x += run.width
        return output
      })
      .join('\n')
  }
  function paint(node: Drawing, parent: Style, commands: string[]) {
    const { attrs: a, tag } = node
    if (a.visibility === 'hidden' || tag === 'title') return
    const music = a.class?.split(/\s+/).includes('greciliae')
    const ink = a.color ?? parent.color
    const inherited = (fill: string) => (fill === 'currentColor' ? ink : fill)
    const style = {
      family: familyOf(a, parent.family, !!music),
      size: Number(a['font-size'] ?? parent.size),
      anchor: a['text-anchor'] ?? parent.anchor,
      color: ink,
      fill: music && !a.stroke ? ink : inherited(a.fill ?? parent.fill),
    }
    if (a.transform) commands.push('q', transform(a.transform))
    const coordinate = (key: string) => num(Number(a[key] ?? 0))
    switch (tag) {
      case 'svg':
      case 'g':
        for (const child of node.children)
          if (typeof child !== 'string') paint(child, style, commands)
        break
      case 'image': {
        const image = jpeg(a.href ?? a['xlink:href'] ?? '')
        commands.push(`q ${coordinate('width')} 0 0 ${num(-Number(a.height))} ${coordinate('x')} ${num(Number(a.y) + Number(a.height))} cm /${image.name} Do Q`)
        break
      }
      case 'text':
        commands.push(text(node, style))
        break
      case 'line':
      case 'path': {
        if (!a.stroke) {
          commands.push(`${color(style.fill)} rg ${outline(a.d)} f`)
          break
        }
        const path =
          tag === 'line'
            ? `${coordinate('x1')} ${coordinate('y1')} m ${coordinate('x2')} ${coordinate('y2')} l`
            : /[Vv]/.test(a.d) ? bars(a.d) : outline(a.d.trim())
        if (!path) throw new Error('Traçado desconhecido na partitura.')
        commands.push(`${color(inherited(a.stroke))} RG ${coordinate('stroke-width')} w ${path} S`)
        break
      }
      case 'circle':
        commands.push(color(style.fill) + ' rg', circle(+a.cx, +a.cy, +a.r))
        break
      default:
        throw new Error('Elemento gráfico sem suporte no PDF: ' + tag)
    }
    if (a.transform) commands.push('Q')
  }
  const width = (widthMM * 72) / 25.4,
    height = (heightMM * 72) / 25.4
  const contents = pages.map((page) => {
    const scale = width / Number(page.attrs.viewBox.split(' ')[2])
    const commands = [`q ${num(scale)} 0 0 ${num(-scale)} 0 ${num(height)} cm`]
    paint(
      page,
      {
        family: 'Latin Modern Roman',
        size: 12,
        anchor: 'start',
        color: '#000000',
        fill: '#000000',
      },
      commands,
    )
    commands.push('Q')
    return commands.join('\n')
  })
  const resources =
    '/Font << ' + (await Promise.all(Array.from(fonts.values(), (face) => face.embed(pdf, optimize)))).join(' ') + ' >>' +
    (images.size ? ' /XObject << ' + [...images.values()].map(({ name, ref }) => '/' + name + ' ' + ref).join(' ') + ' >>' : '')
  return pdf.finish(
    contents.map((commands) => pdf.page(num(width), num(height), resources, commands)),
  )
}
