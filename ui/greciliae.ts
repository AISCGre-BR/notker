// Greciliae 6.1.0. Os códigos da área de uso privado dependem da versão da fonte.
// A fonte usa 1.000 unidades por em e 157,5 por grau da pauta.
import { staffIndex, type Note, type Clef, type Orientation, type Liquescence } from './model'

// Uma entrelinha vale 100 unidades do viewBox, em qualquer tamanho de papel.
export const lineGap = 100
const scale = lineGap / 315
export const fontSize = 1000 * scale
export const custos = { up: '\ue012', down: '\ue00f' }
export const repeatStep = (166 + 75) * scale
export const clefFlatOffset = (clef: Clef) => lineGap * (clef.key === 'c' ? 0.5 : clef.line <= 2 ? -1.5 : 2)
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
  FlexusOriscusInusitatus: {
    Normal: 0xe1c3,
    Deminutus: 0xe1f3,
    AuctusAscending: 0xe20d,
    AuctusDescending: 0xe23d,
  },
  // A fonte não tem a forma deminuta com haste.
  FlexusOriscusScapus: {
    Normal: 0xe1d3,
    Deminutus: 0xe1ee,
    AuctusAscending: 0xe21d,
    AuctusDescending: 0xe24d,
  },
  FlexusOriscusScapusInusitatus: {
    Normal: 0xe1de,
    Deminutus: 0xe1f3,
    AuctusAscending: 0xe228,
    AuctusDescending: 0xe258,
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
  // Sem a haste inicial, para seguir o ataque escolhido em `lead`.
  TorculusResupinusFlexus: {
    Normal: 0xe880,
    Deminutus: 0xebb9,
    AuctusAscending: 0xeaa6,
    AuctusDescending: 0xe993,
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
  TorculusResupinusQuilisma: {
    Normal: 0xedc6,
    Deminutus: 0xef3d,
    AuctusAscending: 0xf22b,
    AuctusDescending: 0xf3a2,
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
  if (kind === 'TorculusResupinusFlexus') return kind
  if (onset === 'InitioDebilis') {
    if (kind === 'TorculusResupinus') return kind + 'Debilis'
    if (kind === 'Podatus' || kind === 'PesQuadratum') return 'PesDebilis'
    if (kind === 'Torculus') return 'TorculusDebilis'
    return
  }
  if (first.shape === 'QuilismaQuadratum' && kind === 'PesQuadratum') return 'QuilismaPesQuadratum'
  if (first.shape === 'Quilisma') {
    if (kind === 'Podatus') return 'QuilismaPes'
    if (['Torculus', 'TorculusLiquescens', 'TorculusResupinus'].includes(kind))
      return kind + 'Quilisma'
    return
  }
  if (first.shape === 'Oriscus' || first.shape === 'OriscusScapus') {
    if (kind === 'Podatus') return 'PesQuassus'
    if (kind === 'Flexa')
      return 'Flexus' + first.shape + (glyph.orientation === 'Ascending' ? 'Inusitatus' : '')
    return
  }
  return kind
}

// O torculus resupinus flexus une dois caracteres: o ataque e o porrectus flexus.
function lead(first: Note, interval: number) {
  let base = 0xf41f
  if (first.glyph?.onset === 'InitioDebilis') base = 0xf424
  else if (first.shape.startsWith('Quilisma')) base = 0xf429
  else if (first.shape.startsWith('Oriscus')) base = 0xf42e
  return String.fromCodePoint(base + interval - 1)
}

// Deslocamento até a variante de haste longa (5) ou aberta (10) da clivis.
// A haste aberta só existe no intervalo de segunda.
function queueOffset(lower: number, interval: number) {
  const second = interval === 1
  if (second && lower <= 3) return 10
  return (lower % 2 === 0) === second ? 5 : 0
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
  if (name === 'TorculusResupinusFlexus') {
    const advance = a === 1 ? 166 : 148
    return [
      83,
      ...centersFor('PorrectusFlexus', intervals.slice(1), ending).map((x) => x + advance),
    ]
  }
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
  if (notes.length < 2) return
  const name = family(notes[0])
  if (!name) return
  const ending = notes.at(-1)?.liquescence ?? 'Normal'
  const base = families[name]?.[ending]
  if (!base) return
  const intervals = notes
    .slice(1)
    .map((note, i) => Math.abs(staffIndex(note.position) - staffIndex(notes[i].position)))
  if (intervals.some((d) => d < 1 || d > 5)) return
  const fused = name === 'TorculusResupinusFlexus'
  const variant = intervals.slice(fused ? 1 : 0).reduce((offset, d) => offset * 5 + d - 1, 0)
  const [first, second] = notes.map((note) => staffIndex(note.position))
  const small = ending === 'Deminutus'
  // No porrectus, só a primeira nota em linha acima da base alonga a haste.
  const long = first % 2 === 1 && first > 3
  let queue = 0
  if (name === 'Flexa' || (name.startsWith('FlexusOriscusScapus') && !small))
    queue = queueOffset(second, intervals[0])
  else if (
    ending === 'Normal' &&
    ['PesQuadratum', 'QuilismaPesQuadratum', 'PesQuassus'].includes(name)
  )
    queue = queueOffset(first, intervals[0])
  else if (name === 'Ancus') queue = queueOffset(second, intervals[0]) === 5 ? 25 : 0
  else if (name === 'Salicus' && ending === 'Normal')
    queue = queueOffset(second, intervals[1]) === 5 ? 25 : 0
  else if (name === 'Porrectus' && long && (small || intervals[0] === 1)) queue = 25
  else if (name === 'PorrectusFlexus' && long && intervals[0] === 1) queue = 125
  let centers = centersFor(name, intervals, ending)
  if (fused && notes[0].glyph?.onset === 'InitioDebilis') {
    const shift = centers[1] - (65 + 83)
    centers = [42, ...centers.slice(1).map((x) => x - shift)]
  }
  const last = centers[centers.length - 1]
  const width = last + (name === 'PesDebilis' && ending === 'Deminutus' ? 41 : 83)
  return {
    text:
      (fused ? lead(notes[0], intervals[0]) : '') + String.fromCodePoint(base + variant + queue),
    // O ataque e o corpo unidos ficam na altura da segunda nota.
    fused,
    width: width * scale,
    centers: centers.map((x) => x * scale),
  }
}
