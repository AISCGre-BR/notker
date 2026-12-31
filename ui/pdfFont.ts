import { files } from './export'
import { fontPath } from './fonts'
import type { PdfWriter } from './pdf'
import { subsetFont } from './fontSubset'

export const hex = (n: number) => n.toString(16).padStart(4, '0')

// Somente as fontes distribuídas pelo aplicativo. O PDF usa o próprio índice
// do glifo como CID, sem recodificar o alfabeto privado das fontes gregorianas.
export function pdfFont(family: string, resource: string) {
  const path = family === 'Junicode' ? './fonts/Junicode-Regular.otf' : fontPath(family)
  const bytes = Uint8Array.from(atob(files[path].split(',')[1]), (c) => c.charCodeAt(0))
  const data = new DataView(bytes.buffer)
  const u16 = (at: number) => data.getUint16(at)
  const u32 = (at: number) => data.getUint32(at)
  const tables: Record<string, number> = {}
  for (let i = 0; i < u16(4); i++) {
    const pos = 12 + 16 * i
    tables[String.fromCharCode(...bytes.subarray(pos, pos + 4))] = u32(pos + 8)
  }
  const { head, hhea, hmtx, cmap, name } = tables
  const em = u16(head + 18)
  const metric = (at: number) => Math.round((data.getInt16(at) * 1000) / em)
  const bbox = [36, 38, 40, 42].map((offset) => metric(head + offset)).join(' ')
  const ascent = metric(hhea + 4),
    descent = metric(hhea + 6)
  const last = u16(hhea + 34) - 1
  let postscript = family.replace(/[^a-zA-Z0-9-]/g, '')
  for (let i = 0; i < u16(name + 2); i++) {
    const pos = name + 6 + i * 12
    if (u16(pos) !== 3 || u16(pos + 6) !== 6) continue
    const start = name + u16(name + 4) + u16(pos + 10)
    postscript = String.fromCharCode(...bytes.subarray(start, start + u16(pos + 8))).replace(
      /[^a-zA-Z0-9-]/g,
      '',
    )
    break
  }
  // cmap Unicode, formatos 4 (BMP) e 12 (inclui planos suplementares).
  let map = 0
  for (let i = 0; i < u16(cmap + 2); i++) {
    const pos = cmap + 4 + i * 8
    if (u16(pos) !== 0 && u16(pos) !== 3) continue
    const sub = cmap + u32(pos + 4)
    if (u16(sub) === 4) map = sub
    if (u16(sub) === 12) {
      map = sub
      break
    }
  }
  if (!map) throw new Error('Tabela Unicode ausente em ' + family)
  const wide = u16(map) === 12
  const count = wide ? u32(map + 12) : u16(map + 6) / 2
  function lookup(code: number) {
    let lo = 0,
      hi = count
    while (lo < hi) {
      const mid = (lo + hi) >> 1
      const end = wide ? u32(map + 20 + mid * 12) : u16(map + 14 + mid * 2)
      if (end < code) lo = mid + 1
      else hi = mid
    }
    if (lo === count) return 0
    if (wide) {
      const pos = map + 16 + lo * 12
      return code < u32(pos) ? 0 : u32(pos + 8) + code - u32(pos)
    }
    const at = map + 16 + count * 2 + lo * 2
    const start = u16(at)
    if (code < start) return 0
    const delta = u16(at + count * 2)
    const range = at + count * 4
    if (!u16(range)) return (code + delta) & 65535
    const id = u16(range + u16(range) + (code - start) * 2)
    return id ? (id + delta) & 65535 : 0
  }
  const used = new Map<number, { width: number; unicode: string }>()
  function glyph(c: string) {
    const id = lookup(c.codePointAt(0)!)
    if (!id) return
    const width = Math.round((u16(hmtx + 4 * Math.min(last, id)) * 1000) / em)
    used.set(id, {
      width,
      unicode: c
        .split('')
        .map((unit) => hex(unit.charCodeAt(0)))
        .join(''),
    })
    return { id, width }
  }
  async function embed(pdf: PdfWriter, optimize: boolean) {
    if (!used.size) return ''
    const cff = !!tables['CFF ']
    const subset = optimize ? subsetFont(bytes, used.keys()) : undefined
    const fontBytes = subset ?? bytes
    // Each face has a unique subset name within the PDF.
    const name = subset ? String.fromCharCode(...Array.from({ length: 6 }, (_, i) =>
      65 + Math.floor(Number(resource.slice(1)) / 26 ** i) % 26)) + '+' + postscript : postscript
    const data = new Blob([fontBytes.slice().buffer])
    let stream = data, filter = ''
    if (optimize && typeof CompressionStream !== 'undefined') {
      try {
        const compressed = await new Response(data.stream().pipeThrough(new CompressionStream('deflate'))).blob()
        if (compressed.size < data.size) { stream = compressed; filter = ' /Filter /FlateDecode' }
      } catch { /* Uncompressed PDF streams are also valid. */ }
    }
    const file = pdf.stream(stream,
      (cff ? '/Subtype /OpenType' : '/Length1 ' + fontBytes.length) + filter)
    const descriptor = pdf.add(
      `<< /Type /FontDescriptor /FontName /${name} /Flags 4 /FontBBox [${bbox}] /ItalicAngle 0 /Ascent ${ascent} /Descent ${descent} /CapHeight ${ascent} /StemV 80 /FontFile${cff ? 3 : 2} ${file} >>`,
    )
    const entries = [...used].sort(([a], [b]) => a - b)
    const widths = entries.map(([id, g]) => `${id} [${g.width}]`).join(' ')
    const child = pdf.add(
      `<< /Type /Font /Subtype /${cff ? 'CIDFontType0' : 'CIDFontType2 /CIDToGIDMap /Identity'} /BaseFont /${name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor ${descriptor} /W [${widths}] >>`,
    )
    let mapping =
      '/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Notker-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n'
    for (let i = 0; i < entries.length; i += 100) {
      const batch = entries.slice(i, i + 100)
      mapping +=
        batch.length +
        ' beginbfchar\n' +
        batch.map(([id, g]) => `<${hex(id)}> <${g.unicode}>`).join('\n') +
        '\nendbfchar\n'
    }
    const unicode = pdf.stream(
      new Blob([mapping, 'endcmap\nCMapName currentdict /CMap defineresource pop\nend end\n']),
    )
    const font = pdf.add(
      `<< /Type /Font /Subtype /Type0 /BaseFont /${name} /Encoding /Identity-H /DescendantFonts [${child}] /ToUnicode ${unicode} >>`,
    )
    return `/${resource} ${font}`
  }
  return { resource, glyph, embed }
}
