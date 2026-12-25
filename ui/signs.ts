import { lineGap, noteWidth } from './greciliae'
import type { MusicSymbol } from './model'

type Stroke = { start: number; end: number; y: number; bridge: boolean }
export type Signs = {
  x: number
  y: number
  symbol: MusicSymbol
  strokes?: Stroke[]
  dots?: number[]
  vertical?: number
}

// As posições abaixo são relativas ao centro da nota. Uma mora em linha
// procura um espaço livre, e duas moras podem acompanhar as duas alturas.
export function placeSigns(glyphs: Signs[]) {
  const half = lineGap / 2
  const notes: Signs[] = []
  let span: { glyph: Signs; stroke: Stroke }[] = []
  function finish() {
    if (span.length > 1) {
      const side = Math.sign(span[0].stroke.y)
      const y = side * Math.max(...span.map(({ glyph, stroke }) => side * (glyph.y + stroke.y)))
      for (const [i, { glyph, stroke }] of span.entries()) {
        stroke.y = y - glyph.y
        const next = span[i + 1]
        if (next) stroke.end = next.glyph.x - glyph.x + next.stroke.start
      }
    }
    span = []
  }
  for (const [index, glyph] of glyphs.entries()) {
    const n = glyph.symbol
    if (n.kind !== 'note') {
      notes.length = 0
      continue
    }
    const prev = notes.at(-1)
    const stacked = prev?.x === glyph.x
    const side = stacked && prev.y > glyph.y ? -1 : 1
    if (n.vertical) glyph.vertical = (n.ictus || side) * half
    if (n.mora) {
      // Em i.h. e h.i., a nota vizinha no mesmo glifo já ocupa o espaço de
      // cima. O ponto da nota em linha desce, como no Gregorio.
      const next = glyphs[index + 1]
      const follows =
        !n.glyph &&
        prev?.y === glyph.y - half &&
        prev.symbol.kind === 'note' &&
        prev.symbol.mora > 0
      const down = follows || (next?.x === glyph.x && next.y === glyph.y - half)
      const positions: number[] = []
      for (let i = 0; i < n.mora; i++) {
        const paired = n.mora === 2 && i === 1 && prev && prev.y !== glyph.y
        const y = paired ? prev!.y - glyph.y : 0
        const forced = n.dots[i]
        const direction = forced || ((paired && y > 0) || (i === 0 && down) ? 1 : -1)
        let dot = (glyph.y + y) % lineGap === 0 ? y + direction * half : y
        if (positions.includes(dot)) dot += (forced || (dot < 0 ? 1 : -1)) * lineGap
        positions.push(dot)
      }
      glyph.dots = positions
    }
    notes.push(glyph)
    // ghg___ estende o episema para as duas notas anteriores.
    for (const [i, options] of n.episemas.entries()) {
      const target = notes.at(-1 - i)
      if (!target) break
      const next = glyphs[index - i + 1]
      const under =
        options.includes('0') ||
        (!options.includes('1') && next?.x === target.x && next.y < target.y)
      const sign = under ? 1 : -1
      const width = noteWidth * (/[345]/.test(options) ? 2 / 3 : 1)
      const shift =
        ((noteWidth - width) / 2) * (options.includes('3') ? -1 : options.includes('5') ? 1 : 0)
      const distance = target.y % lineGap === 0 ? half : lineGap
      const extra =
        target.vertical && Math.sign(target.vertical) === sign && distance === half ? lineGap : 0
      const stroke = {
        bridge: !options.includes('2') && width === noteWidth,
        start: shift - width / 2,
        end: shift + width / 2,
        y: sign * (distance + extra),
      }
      target.strokes ??= []
      target.strokes.push(stroke)
    }
  }
  for (const glyph of glyphs) {
    const stroke = glyph.strokes?.[0]
    const prev = span.at(-1)
    if (
      !stroke?.bridge ||
      (prev &&
        (glyph.x <= prev.glyph.x ||
          glyph.x - prev.glyph.x > noteWidth * 1.65 ||
          Math.sign(stroke.y) !== Math.sign(prev.stroke.y) ||
          Math.abs(glyph.y - prev.glyph.y) > lineGap))
    )
      finish()
    if (stroke?.bridge) span.push({ glyph, stroke })
  }
  finish()
}
