// Sinais que podem ser retirados de uma vez, na peça aberta ou ao abrir do GregoBase.
export const cleanLabels = {
  episemas: ['Episemas horizontais', 'Com as alturas ajustadas à mão.'],
  ictus: ['Episemas verticais (ictus)', ''],
  moras: ['Pontos mora', ''],
  heights: ['Só as alturas manuais dos episemas', 'O episema fica, na altura calculada.'],
  repeats: ['ij. e iij.', 'As indicações de repetição na letra.'],
  stars: ['Asteriscos (*)', ''],
} as const
export type CleanKey = keyof typeof cleanLabels
/** Quebra posta depois das barras duplas: "z" estica a pauta e "Z" não. */
export type Breaks = 'z' | 'Z' | null
export type Clean = Record<CleanKey, boolean> & { breaks: Breaks }
export const cleanKeys = Object.keys(cleanLabels) as CleanKey[]
export const cleanNothing = (): Clean =>
  ({ ...Object.fromEntries(cleanKeys.map((key) => [key, false])), breaks: null }) as Clean
/** Quantas escolhas estão feitas. */
export const cleans = (options: Clean) =>
  cleanKeys.filter((key) => options[key]).length + (options.breaks ? 1 : 0)

/** As escolhas valem para a busca no GregoBase e para Editar → Retirar sinais. */
export function readClean(): Clean {
  const options = cleanNothing()
  try {
    const saved = JSON.parse(localStorage.getItem('notker.clean') ?? '{}')
    for (const key of cleanKeys) if (saved[key] === true) options[key] = true
    if (saved.breaks === 'z' || saved.breaks === 'Z') options.breaks = saved.breaks
  } catch {
    // Sem escolhas legíveis, nada é retirado.
  }
  return options
}
export function writeClean(options: Clean) {
  try {
    localStorage.setItem('notker.clean', JSON.stringify(options))
  } catch {
    // A escolha vale só nesta sessão.
  }
}
