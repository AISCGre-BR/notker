import { lineGap, noteWidth } from './greciliae'

// As coordenadas são da pauta já justificada. Um arco variável pode
// atravessar uma quebra e é retomado a partir da margem seguinte.
export type Bracket = { kind: string; x: number; end: number; y: number }
export function bracketPath({ kind, x, end, y }: Bracket) {
  const center = (x + end) / 2
  const h = lineGap * 0.4
  const k = Math.min(h, (end - x) / 5)
  if (kind === 'ob')
    return `M${x} ${y}C${center - k} ${y - h * 1.4} ${center + k} ${y - h * 1.4} ${end} ${y}`
  return `M${x} ${y}C${x + k} ${y - h} ${center - k} ${y} ${center} ${y - h}C${center + k} ${y} ${end - k} ${y - h} ${end} ${y}`
}

export function brackets(mm: number) {
  let pending = ''
  return (points: { code: string; x: number }[], left: number, right: number, y: number) => {
    const arcs: Bracket[] = []
    let from = left
    for (const { code, x } of points) {
      const match = /^\[(ob|ocb|ocba):([01])(?:;([\d.]+)mm|([{}]))\]$/.exec(code)
      if (!match) continue
      const [, kind, edge, length, side] = match
      const at = x + ((edge === '1' ? -1 : 1) * noteWidth) / 2
      if (length && Number(length) > 0)
        arcs.push({ kind, x: at, end: Math.min(at + Number(length) * mm, right), y })
      else if (side === '{') {
        pending = kind
        from = at
      } else if (pending === kind && side === '}') {
        arcs.push({ kind, x: from, end: at, y })
        pending = ''
      }
    }
    if (pending) arcs.push({ kind: pending, x: from, end: right, y })
    return arcs
  }
}
