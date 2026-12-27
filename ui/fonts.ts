export const musicFonts = [
  'greciliae',
  'gregorio',
  'granapadano',
  'greciliae-op',
  'gregorio-op',
  'granapadano-op',
]
export const textFiles: Record<string, string> = {
  'Latin Modern Roman': 'lmroman10-regular',
  'Latin Modern Sans': 'lmsans10-regular',
  'Latin Modern Caps': 'lmromancaps10-regular',
  'TeX Gyre Pagella': 'texgyrepagella-regular',
  'TeX Gyre Termes': 'texgyretermes-regular',
  'Crimson Pro': 'CrimsonPro-Regular',
}
export const textFonts = Object.keys(textFiles)
/** Fontes do sistema já carregadas nesta sessão. */
export const loadedFonts = new Set<string>()
export const fontRoles = [
  ['textFont', 'Letra'],
  ['titleFont', 'Título'],
  ['subtitleFont', 'Subtítulo'],
  ['commentaryFont', 'Referência'],
  ['aboveFont', 'Texto acima da pauta'],
  ['initialFont', 'Capitular'],
  ['modeFont', 'Modo'],
] as const
export function fontPath(name: string) {
  const file = textFiles[name] ?? name
  // A Crimson Pro só é distribuída em TrueType, como as fontes musicais.
  return './fonts/' + file + (textFiles[name] && name !== 'Crimson Pro' ? '.otf' : '.ttf')
}
