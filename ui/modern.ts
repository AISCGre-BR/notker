import { pitchNames, staffIndex, type Clef, type Note, type Score } from './model'

// Opções da vista Moderna. O desenho é feito em Rust, em render/src/modern.rs.
export const modernClefs = {
  treble: 'Clave de sol',
  treble8: 'Clave de sol, oitava abaixo',
  bass: 'Clave de fá',
} as const
export type ModernOptions = {
  modern: keyof typeof modernClefs
  /** Semitons, de -12 a 12. */
  transpose: number
  ictus: boolean
}
const key = 'notker.modern'
export const modernDefaults: ModernOptions = { modern: 'treble', transpose: 0, ictus: true }
export const clampTranspose = (value: number) => Math.max(-12, Math.min(12, Math.round(value) || 0))

// Na pauta moderna, tanto a clave de fá quanto a de sol com 8 soam uma oitava abaixo.
export const clefOffset = (clef: ModernOptions['modern']) => (clef === 'treble' ? 0 : -12)

const degrees = ['Do', 'Re', 'Mi', 'Fa', 'Sol', 'La', 'Si']
const natural = [0, 2, 4, 5, 7, 9, 11]

export function openingClef(score: Score | undefined): Clef {
  for (const group of score?.groups ?? []) {
    const first = group.symbols.find((s) => s.kind === 'clef' || s.kind === 'note')
    if (first?.kind === 'clef') return first
    if (first) break
  }
  // Sem clave explícita, o dó fica na linha superior.
  return { kind: 'clef', key: 'c', line: score?.lines ?? 4, flat: false }
}

function transposedDegree(degree: number, transpose: number, flat: boolean) {
  // Cada quinta avança sete semitons e quatro graus. Prefira a armadura mais simples.
  let fifths = (7 * (transpose + 12)) % 12
  if (fifths > (flat ? 6 : 5)) fifths -= 12
  const step = (degree + 4 * fifths) % 7
  return step < 0 ? step + 7 : step
}

/** Usa a mesma grafia da armadura de render/src/modern.rs, inclusive com a clave bemolizada. */
export function firstNoteOptions(
  first: Note | undefined,
  opening: Clef,
  clef: ModernOptions['modern'],
) {
  if (!first) return []
  const degree = first.pitch
    ? degrees.indexOf(first.pitch)
    : staffIndex(first.position) - (2 * opening.line + 1)
  const original = first.semitones + clefOffset(clef)
  return Array.from({ length: 25 }, (_, index) => {
    const transpose = index - 12
    const step = transposedDegree(degree, transpose, opening.flat)
    const distance = original + transpose - natural[step]
    const octave = Math.round(distance / 12)
    const alter = distance - octave * 12
    const accidental = alter < 0 ? '♭'.repeat(-alter) : '♯'.repeat(alter)
    const pitch = pitchNames[degrees[step]] + accidental + ' ' + (4 + octave)
    const interval = transpose > 0 ? '+' + transpose : transpose || 'orig.'
    return { transpose, label: `${pitch} (${interval})` }
  })
}

/** A transposição é de cada peça, então não passa de uma sessão para outra. */
export function readModern(): ModernOptions {
  const next = { ...modernDefaults }
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? '{}')
    if (Object.hasOwn(modernClefs, saved.modern)) next.modern = saved.modern
    if (typeof saved.ictus === 'boolean') next.ictus = saved.ictus
  } catch {
    // Sem opções legíveis, valem os padrões.
  }
  return next
}
export function saveModern({ modern, ictus }: ModernOptions) {
  try {
    localStorage.setItem(key, JSON.stringify({ modern, ictus }))
  } catch {
    // Sem armazenamento, as opções valem só nesta sessão.
  }
}
export function transposeLabel(semitones: number) {
  if (!semitones) return 'Altura original'
  const count = Math.abs(semitones)
  return `${count} ${count === 1 ? 'semitom' : 'semitons'} ${semitones > 0 ? 'acima' : 'abaixo'}`
}
