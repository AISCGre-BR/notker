// Sparse font subsets: preserve GIDs (the PDF uses them as CIDs), widths,
// hinting and Unicode. No renumbering of either music or composite glyphs.
type Tables = Map<string, Uint8Array>
const view = (data: Uint8Array) => new DataView(data.buffer, data.byteOffset, data.byteLength)
const aligned = (n: number) => Math.ceil(n / 4) * 4

function tablesOf(bytes: Uint8Array): Tables {
  const d = view(bytes)
  const tables: Tables = new Map()
  for (let i = 0; i < d.getUint16(4); i++) {
    const p = 12 + i * 16
    const offset = d.getUint32(p + 8),
      length = d.getUint32(p + 12)
    if (offset + length > bytes.length) throw new Error('Invalid font table')
    tables.set(
      String.fromCharCode(...bytes.subarray(p, p + 4)),
      bytes.subarray(offset, offset + length),
    )
  }
  return tables
}
function checksum(bytes: Uint8Array) {
  let sum = 0
  for (let i = 0; i < bytes.length; i += 4)
    sum =
      (sum +
        ((bytes[i] << 24) |
          ((bytes[i + 1] ?? 0) << 16) |
          ((bytes[i + 2] ?? 0) << 8) |
          (bytes[i + 3] ?? 0))) >>>
      0
  return sum
}
function pack(original: Uint8Array, tables: Tables) {
  const entries = [...tables].sort(([a], [b]) => (a < b ? -1 : 1))
  const head = tables.get('head')!.slice()
  view(head).setUint32(8, 0)
  tables.set('head', head)
  const out = new Uint8Array(
    12 + 16 * entries.length + entries.reduce((n, [, data]) => n + aligned(data.length), 0),
  )
  out.set(original.subarray(0, 4))
  const d = view(out),
    power = 2 ** Math.floor(Math.log2(entries.length))
  d.setUint16(4, entries.length)
  d.setUint16(6, power * 16)
  d.setUint16(8, Math.log2(power))
  d.setUint16(10, 16 * (entries.length - power))
  let offset = 12 + 16 * entries.length,
    headOffset = 0
  for (const [i, [tag]] of entries.entries()) {
    const bytes = tables.get(tag)!,
      p = 12 + i * 16
    out.set(
      [...tag].map((c) => c.charCodeAt(0)),
      p,
    )
    d.setUint32(p + 4, checksum(bytes))
    d.setUint32(p + 8, offset)
    d.setUint32(p + 12, bytes.length)
    out.set(bytes, offset)
    if (tag === 'head') headOffset = offset
    offset += aligned(bytes.length)
  }
  d.setUint32(headOffset + 8, (0xb1b0afba - checksum(out)) >>> 0)
  return out
}
function trueType(tables: Tables, used: Set<number>) {
  const head = tables.get('head')!.slice(),
    glyf = tables.get('glyf')!,
    loca = view(tables.get('loca')!),
    count = view(tables.get('maxp')!).getUint16(4)
  const long = view(head).getInt16(50) === 1
  const offset = (id: number) => (long ? loca.getUint32(id * 4) : loca.getUint16(id * 2) * 2)
  const keep = new Set<number>()
  function include(id: number) {
    if (keep.has(id)) return
    if (id >= count) throw new Error('Invalid composite glyph')
    keep.add(id)
    const start = offset(id),
      end = offset(id + 1)
    if (start === end) return
    if (start > end || end > glyf.length) throw new Error('Invalid glyph bounds')
    const d = view(glyf.subarray(start, end))
    if (d.getInt16(0) >= 0) return
    let p = 10,
      flags: number
    do {
      flags = d.getUint16(p)
      include(d.getUint16(p + 2))
      p += 4 + (flags & 1 ? 4 : 2) + (flags & 8 ? 2 : flags & 64 ? 4 : flags & 128 ? 8 : 0)
    } while (flags & 32)
  }
  for (const id of used) include(id)
  const nextLoca = new Uint8Array((count + 1) * 4),
    locations = view(nextLoca)
  const chunks: Uint8Array[] = []
  let size = 0
  for (let id = 0; id < count; id++) {
    locations.setUint32(id * 4, size)
    if (!keep.has(id)) continue
    const chunk = glyf.subarray(offset(id), offset(id + 1))
    chunks.push(chunk)
    size += chunk.length
  }
  locations.setUint32(count * 4, size)
  const next = new Uint8Array(size)
  let p = 0
  for (const chunk of chunks) {
    next.set(chunk, p)
    p += chunk.length
  }
  view(head).setInt16(50, 1)
  tables.set('head', head)
  tables.set('loca', nextLoca)
  tables.set('glyf', next)
  // CIDToGIDMap and cmap carry the identity in the PDF; an exhaustive
  // PostScript glyph-name list is not needed (especially for music fonts).
  const post = tables.get('post')
  if (post && post.length >= 32) {
    const header = post.slice(0, 32)
    view(header).setUint32(0, 0x00030000)
    tables.set('post', header)
  }
  return keep.size < count
}

// CFF INDEX with original offset width. Preserve original table locations:
// CharStrings is replaced by a sparse INDEX followed by zero padding, so
// Private DICT / subroutine / charset offsets remain valid. PDF Flate removes
// the padding. Retain all StandardEncoding glyphs for Type 2 seac composites.
function cffIndex(data: Uint8Array, start: number) {
  const d = view(data),
    count = d.getUint16(start)
  if (!count) return { entries: [] as Uint8Array[], end: start + 2, width: 0 }
  const width = data[start + 2]
  if (width < 1 || width > 4) throw new Error('Invalid CFF INDEX')
  const base = start + 3 + (count + 1) * width - 1
  function offset(i: number) {
    let n = 0
    for (let j = 0; j < width; j++) n = n * 256 + d.getUint8(start + 3 + i * width + j)
    return base + n
  }
  const end = offset(count)
  if (end > data.length || offset(0) !== base + 1) throw new Error('Invalid CFF INDEX length')
  return {
    entries: Array.from({ length: count }, (_, i) => {
      if (offset(i) > offset(i + 1)) throw new Error('Invalid CFF offset')
      return data.subarray(offset(i), offset(i + 1))
    }),
    end,
    width,
  }
}
function cffDict(data: Uint8Array) {
  const d = view(data),
    dict = new Map<number, number[]>()
  let args: number[] = []
  for (let i = 0; i < data.length;) {
    const b = data[i++]
    if (b <= 21) {
      const op = b === 12 ? 1200 + data[i++] : b
      dict.set(op, args)
      args = []
    } else if (b === 28) {
      args.push(d.getInt16(i))
      i += 2
    } else if (b === 29) {
      args.push(d.getInt32(i))
      i += 4
    } else if (b === 30) {
      // real number, irrelevant to INDEX offsets
      while (i < data.length) {
        const byte = data[i++]
        if ((byte & 15) === 15 || byte >> 4 === 15) break
      }
      args.push(NaN)
    } else if (b >= 32 && b <= 246) args.push(b - 139)
    else if (b >= 247 && b <= 250) args.push((b - 247) * 256 + data[i++] + 108)
    else if (b >= 251 && b <= 254) args.push(-(b - 251) * 256 - data[i++] - 108)
    else throw new Error('Unknown CFF DICT operand')
  }
  return dict
}
function compactCff(tables: Tables, used: Set<number>) {
  const original = tables.get('CFF ')!,
    d = view(original)
  if (original[0] !== 1) return false
  const names = cffIndex(original, original[2])
  const top = cffIndex(original, names.end)
  if (top.entries.length !== 1) return false
  const dict = cffDict(top.entries[0])
  if (dict.has(1230)) return false // CID-keyed CFF needs a separate FDArray policy.
  const start = dict.get(17)?.[0] ?? -1
  if (start < 0 || !Number.isInteger(start)) return false
  const index = cffIndex(original, start),
    count = index.entries.length
  if (count !== view(tables.get('maxp')!).getUint16(4)) return false
  const charset = dict.get(15)?.[0] ?? 0
  // StandardEncoding seac uses only standard strings. For predefined expert
  // charsets conservatively keep the original (no inference of component IDs).
  if (charset === 1 || charset === 2) return false
  if (charset === 0) {
    for (let id = 0; id < Math.min(count, 229); id++) used.add(id)
  } else {
    let p = charset + 1,
      id = 1
    const format = d.getUint8(charset)
    if (format > 2) return false
    while (id < count) {
      const sid = d.getUint16(p)
      p += 2
      const extra = format === 0 ? 0 : format === 1 ? d.getUint8(p++) : d.getUint16(p)
      if (format === 2) p += 2
      if (id + extra >= count) return false
      for (let j = 0; j <= extra; j++, id++) if (sid + j <= 228) used.add(id)
    }
  }
  if (used.size >= count) return false
  const next = original.slice(),
    width = index.width
  next.fill(0, start, index.end)
  view(next).setUint16(start, count)
  next[start + 2] = width
  let pos = start + 3 + (count + 1) * width,
    offset = 1
  function writeOffset(i: number) {
    let n = offset
    for (let j = width - 1; j >= 0; j--) {
      next[start + 3 + i * width + j] = n & 255
      n = Math.floor(n / 256)
    }
  }
  for (let id = 0; id < count; id++) {
    writeOffset(id)
    const glyph = used.has(id) ? index.entries[id] : Uint8Array.of(14)
    if (pos + glyph.length > index.end) return false
    next.set(glyph, pos)
    pos += glyph.length
    offset += glyph.length
  }
  writeOffset(count)
  tables.set('CFF ', next)
  return true
}

export function subsetFont(bytes: Uint8Array, glyphs: Iterable<number>) {
  // A font outside the supported static formats is embedded unchanged.
  try {
    const tables = tablesOf(bytes)
    if (['fvar', 'CFF2', 'COLR', 'SVG ', 'CBDT', 'sbix'].some((t) => tables.has(t))) return
    const os = tables.get('OS/2')
    if (os && view(os).getUint16(8) & 0x100) return // license forbids subsetting.
    const used = new Set([0, ...glyphs])
    const subset = tables.has('glyf')
      ? trueType(tables, used)
      : tables.has('CFF ')
        ? compactCff(tables, used)
        : false
    if (!subset) return
    // PDF prepositions glyphs; shaping tables are not used. Keep the font's
    // licensing/name and mapping tables, metrics and hint programs.
    const keep = new Set([
      'head',
      'hhea',
      'hmtx',
      'maxp',
      'cmap',
      'name',
      'OS/2',
      'post',
      'glyf',
      'loca',
      'CFF ',
      'cvt ',
      'fpgm',
      'prep',
      'gasp',
    ])
    for (const tag of tables.keys()) if (!keep.has(tag)) tables.delete(tag)
    return pack(bytes, tables)
  } catch {
    return // unknown/malformed font: don't risk altering the output.
  }
}
