// Cor e tamanho próprios de um texto da folha. São comandos comuns do TeX no próprio GABC, para que
// o Gregorio os aplique sem nada do Notker. O xcolor aceita esta forma da cor sem colchetes, que
// fechariam a tradução e `[alt:…]`.
export type Ink = { color?: string; points?: number }

/** O TeX conta 72,27 pontos por polegada. */
export const pointsPerMm = 72.27 / 25.4
const command = String.raw`\\color\{[^{}]*\}|\\fontsize\{[^{}]*\}\{[^{}]*\}\\selectfont ?`
const start = new RegExp(`^(?:<v>(?:${command})+</v>|(?:${command})+)`)

export function readInk(source: string): Ink {
  const found = start.exec(source)?.[0] ?? ''
  const rgb = /\\color\{rgb,255:red,(\d+);green,(\d+);blue,(\d+)\}/.exec(found)
  const points = Number(/\\fontsize\{([\d.]+)\}/.exec(found)?.[1])
  const ink: Ink = {}
  if (rgb && rgb.slice(1).every((v) => Number(v) < 256))
    ink.color =
      '#' +
      rgb
        .slice(1)
        .map((v) => Number(v).toString(16).padStart(2, '0'))
        .join('')
  if (points > 0) ink.points = points
  return ink
}
export const stripInk = (source: string) => source.replace(start, '')

function commands({ color, points }: Ink) {
  let tex = ''
  if (color) {
    const [r, g, b] = [1, 3, 5].map((at) => parseInt(color.slice(at, at + 2), 16))
    tex += String.raw`\color{rgb,255:red,${r};green,${g};blue,${b}}`
  }
  if (points)
    tex += String.raw`\fontsize{${points}}{${Number((points * 1.2).toFixed(2))}}\selectfont `
  return tex
}
/**
 * Troca a cor e o tamanho de um texto. Na letra e na tradução, o Gregorio só deixa passar comandos
 * entre `<v>` e `</v>`; no texto acima da pauta, eles vão direto.
 */
export function withInk(source: string, ink: Ink, verbatim: boolean) {
  const text = stripInk(source)
  const tex = text && commands(ink)
  return tex ? (verbatim ? '<v>' + tex + '</v>' : tex) + text : text
}
