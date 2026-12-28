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
