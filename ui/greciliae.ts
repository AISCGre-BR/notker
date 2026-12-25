// Greciliae 6.1.0. Os códigos da área de uso privado dependem da versão da fonte.
// A fonte usa 1.000 unidades por em e 157,5 por grau da pauta.
import { staffIndex, type Note, type Orientation, type Liquescence } from './model'

// Uma entrelinha vale 100 unidades do viewBox, em qualquer tamanho de papel.
export const lineGap = 100
const scale = lineGap / 315
export const fontSize = 1000 * scale
export const custos = { up: '\ue012', down: '\ue00f' }
export const repeatStep = (166 + 75) * scale
export const clefWidth = (key: 'c' | 'f') => (key === 'c' ? 166 : 322) * scale
export const noteWidth = 166 * scale
export const baseline = 67 * scale
// O contorno do próprio caractere serve a qualquer forma e fonte. O branco esconde
// as linhas da pauta; o estilo vence a cor definida pela classe greciliae.
export const hollowInk = {
  class: 'hollow',
  fill: '#ffffff',
  style: 'fill:#ffffff',
  stroke: 'currentColor',
  'stroke-width': 18 * scale,
  'stroke-linejoin': 'round',
} as const
export const clefs = { c: '\ue00a', f: '\ue039' }
export const accidentals: Record<string, string> = { x: '\ue03b', y: '\ue041', '#': '\ue059' }

const signs: Record<string, string> = {
  Punctum: '\ue046',
  Virga: '\ue109',
  ReversedVirga: '\ue10f',
  Inclinatum: '\ue017',
  Quilisma: '\ue053',
  QuilismaQuadratum: '\ue053',
  Oriscus: '\ue002',
  OriscusScapus: '\ue002',
  Stropha: '\ue05e',
  Linea: '\ue03f',
  LineaPunctum: '\ue040',
}

export function singleSign(
  shape: string,
  orientation?: Orientation,
  tail?: Liquescence | null,
  position?: string,
) {
  const degree = position ? staffIndex(position) : 4
  const queue = degree <= 3 ? 2 : degree % 2
  if (shape.endsWith('virga') || shape === 'Virga') return String.fromCodePoint(0xe109 + queue)

  const small = tail === 'Deminutus'
  const up = tail === 'AuctusAscending'
  if (shape === 'Inclinatum') {
    if (tail) return small ? '\ue04c' : '\ue04b'
    if (orientation === 'Upright') return '\ue05d'
    if (orientation === 'Ascending') return '\ue007'
  }
  if (shape === 'OriscusScapus')
    return String.fromCodePoint((orientation === 'Descending' ? 0xe11b : 0xe118) + queue)
  if (shape === 'Oriscus') {
    if (small) return '\ue045'
    return orientation === 'Descending' ? '\ue014' : '\ue002'
  }
  if (shape === 'Punctum' && tail) {
    if (small) return '\ue049'
    return up ? '\ue047' : '\ue04a'
  }
  if (shape === 'ReversedVirga')
    return String.fromCodePoint((tail && !small ? (up ? 0xe115 : 0xe112) : 0xe10f) + queue)
  if (shape === 'Stropha' || shape.endsWith('stropha'))
    return tail && !small ? (degree % 2 ? '\ue060' : '\ue05f') : signs.Stropha
  return signs[shape] ?? signs.Punctum
}

// Primeiro caractere de cada família na Greciliae 6.1.0. As variantes
// seguintes são ordenadas pelos intervalos diatônicos de um a cinco graus.
type Ending = 'Normal' | Liquescence
const families: Record<string, Partial<Record<Ending, number>>> = {
  Podatus: { Normal: 0xe11e, Deminutus: 0xe123, AuctusAscending: 0xe17d, AuctusDescending: 0xe196 },
  PesDebilis: {
    Normal: 0xe13c,
    Deminutus: 0xe141,
    AuctusAscending: 0xe182,
    AuctusDescending: 0xe19b,
  },
  PesQuadratum: { Normal: 0xe146, AuctusAscending: 0xe17d, AuctusDescending: 0xe196 },
  PesQuassus: {
    Normal: 0xe15c,
    Deminutus: 0xe132,
    AuctusAscending: 0xe187,
    AuctusDescending: 0xe1a0,
  },
  QuilismaPes: {
    Normal: 0xe128,
    Deminutus: 0xe12d,
    AuctusAscending: 0xe191,
    AuctusDescending: 0xe1aa,
  },
  QuilismaPesQuadratum: { Normal: 0xe172, AuctusAscending: 0xe191, AuctusDescending: 0xe1aa },
  PesAscendensOriscus: { Normal: 0xe1af },
  PesDescendensOriscus: { Normal: 0xe1b4 },
  Flexa: { Normal: 0xe1c8, Deminutus: 0xe1f8, AuctusAscending: 0xe212, AuctusDescending: 0xe242 },
  FlexusOriscus: {
    Normal: 0xe1be,
    Deminutus: 0xe1ee,
    AuctusAscending: 0xe208,
    AuctusDescending: 0xe238,
  },
  Scandicus: { Normal: 0xe263, Deminutus: 0xe27c },
  Ancus: { Deminutus: 0xe295 },
  Salicus: { Normal: 0xe2c7, Deminutus: 0xe2f9, AuctusAscending: 0xe312, AuctusDescending: 0xe32b },
  SalicusFlexus: {
    Normal: 0xe344,
    Deminutus: 0xe3c1,
    AuctusAscending: 0xe43e,
    AuctusDescending: 0xe4bb,
  },
  Torculus: {
    Normal: 0xe538,
    Deminutus: 0xe619,
    AuctusAscending: 0xe5ce,
    AuctusDescending: 0xe583,
  },
  TorculusDebilis: { Normal: 0xe56a, Deminutus: 0xe64b },
  TorculusQuilisma: {
    Normal: 0xe551,
    Deminutus: 0xe632,
    AuctusAscending: 0xe5e7,
    AuctusDescending: 0xe59c,
  },
  TorculusLiquescens: { Deminutus: 0xe664 },
  TorculusLiquescensQuilisma: { Deminutus: 0xe6e1 },
  FlexaFused: {
    Normal: 0xe1b9,
    Deminutus: 0xe1e9,
    AuctusAscending: 0xe203,
    AuctusDescending: 0xe233,
  },
  PorrectusFused: {
    Normal: 0xe77c,
    Deminutus: 0xe835,
    AuctusAscending: 0xe7b3,
    AuctusDescending: 0xe7ea,
  },
  PorrectusFlexus: {
    Normal: 0xe8fd,
    Deminutus: 0xec36,
    AuctusAscending: 0xeb23,
    AuctusDescending: 0xea10,
  },
  TorculusResupinus: {
    Normal: 0xeccc,
    Deminutus: 0xee43,
    AuctusAscending: 0xf131,
    AuctusDescending: 0xf2a8,
  },
  TorculusResupinusDebilis: {
    Normal: 0xed49,
    Deminutus: 0xeec0,
    AuctusAscending: 0xf1ae,
    AuctusDescending: 0xf325,
  },
  Porrectus: {
    Normal: 0xe75e,
    Deminutus: 0xe803,
    AuctusAscending: 0xe795,
    AuctusDescending: 0xe7cc,
  },
}

function family(first: Note) {
  const glyph = first.glyph
  if (!glyph) return
  const { kind, onset } = glyph
  if (
    onset === 'Fused' &&
    !glyph.newElement &&
    first.shape === 'Punctum' &&
    (kind === 'Flexa' || kind === 'Porrectus')
  )
    return kind + 'Fused'
  if (onset === 'InitioDebilis') {
    if (kind === 'TorculusResupinus') return kind + 'Debilis'
    if (kind === 'Podatus' || kind === 'PesQuadratum') return 'PesDebilis'
    if (kind === 'Torculus') return 'TorculusDebilis'
    return
  }
  if (first.shape === 'QuilismaQuadratum' && kind === 'PesQuadratum') return 'QuilismaPesQuadratum'
  if (first.shape === 'Quilisma') {
    if (kind === 'Podatus') return 'QuilismaPes'
    if (kind === 'Torculus' || kind === 'TorculusLiquescens') return kind + 'Quilisma'
    return
  }
  if (first.shape === 'Oriscus' || first.shape === 'OriscusScapus') {
    if (kind === 'Podatus') return 'PesQuassus'
    if (kind === 'Flexa') return 'FlexusOriscus'
    return
  }
  return kind
}

// Posições dos centros em unidades da fonte. No pes e nas terminações
// diminutas, duas notas podem ocupar a mesma coluna em alturas distintas.
function centersFor(name: string, intervals: number[], ending: Ending): number[] {
  const [a, b] = intervals
  const small = ending === 'Deminutus'
  const plain = ending === 'Normal'
  if (name === 'PesDebilis') return small ? [42, 42] : [42, 148]
  if ((name === 'Podatus' || name === 'QuilismaPes') && (plain || small)) return [83, 83]
  if (name === 'PesQuassus' && small) return [83, 83]
  // Um torculus resupinus acrescenta um ataque ao desenho do porrectus.
  if (name.startsWith('TorculusResupinus')) {
    const weak = name.endsWith('Debilis')
    const advance = weak ? 65 : a === 1 ? 166 : 148
    return [
      weak ? 42 : 83,
      ...centersFor('Porrectus', intervals.slice(1), ending).map((x) => x + advance),
    ]
  }
  if (name === 'PorrectusFlexus') {
    const descent = [503, 628, 628, 628, 931][a - 1]
    const third = descent - 83 + (small ? 150 : b === 1 ? 166 : 148)
    return [83, descent - 83, third, third + (small ? 0 : intervals[2] === 1 ? 166 : 148)]
  }
  if (name === 'Porrectus' || name === 'PorrectusFused') {
    if (!plain && !small) {
      const descent = [503, 628, 628, 628, 931][a - 1]
      return [83, descent - 83, descent - 83 + (b === 1 ? 166 : 148)]
    }
    const widths = b === 1 ? [503, 628, 678, 721, 933] : [447, 547, 628, 704, 849]
    const width = widths[a - 1]
    return [83, width - 231, width - 83]
  }
  const centers = [name === 'TorculusDebilis' ? 42 : 83]
  for (const [i, interval] of intervals.entries()) {
    const stacked = i === intervals.length - 1 && (small || name === 'Scandicus')
    let step = interval === 1 ? 166 : 148
    if (name === 'QuilismaPesQuadratum') step = 148
    if (i === 0 && name === 'TorculusDebilis') step = 106
    centers.push(centers[i] + (stacked ? 0 : step))
  }
  return centers
}

export function compound(notes: Note[]) {
  if (notes.length < 2 || notes.slice(0, -1).some((n) => n.mora)) return
  const name = family(notes[0])
  if (!name) return
  const ending = notes.at(-1)?.liquescence ?? 'Normal'
  const base = families[name]?.[ending]
  if (!base) return
  const intervals = notes
    .slice(1)
    .map((note, i) => Math.abs(staffIndex(note.position) - staffIndex(notes[i].position)))
  if (intervals.some((d) => d < 1 || d > 5)) return
  const variant = intervals.reduce((offset, d) => offset * 5 + d - 1, 0)
  // Para a clivis e o pes quadratum, as famílias com haste longa ficam
  // cinco posições depois. A haste aberta só existe no intervalo de segunda.
  let queueOffset = 0
  if (
    name === 'Flexa' ||
    (ending === 'Normal' && ['PesQuadratum', 'QuilismaPesQuadratum', 'PesQuassus'].includes(name))
  ) {
    const lower = staffIndex(notes[name === 'Flexa' ? 1 : 0].position)
    const second = intervals[0] === 1
    if (second && lower <= 3) queueOffset = 10
    else if ((lower % 2 === 0) === second) queueOffset = 5
  }
  if (
    name === 'Porrectus' &&
    intervals[0] === 1 &&
    staffIndex(notes[0].position) % 2 === 1 &&
    staffIndex(notes[0].position) > 3
  )
    queueOffset = 25
  const centers = centersFor(name, intervals, ending)
  const last = centers[centers.length - 1]
  const width = last + (name === 'PesDebilis' && ending === 'Deminutus' ? 41 : 83)
  return {
    text: String.fromCodePoint(base + variant + queueOffset),
    width: width * scale,
    centers: centers.map((x) => x * scale),
  }
}
