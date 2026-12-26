// Cores à mão em todos os seletores: as de uso oficial e as que o usuário salvou neste computador.
import { ref, watch } from 'vue'

export const officialColors = [
  // As rubricas dos libretti pontifícios: magenta puro em CMYK (0, 100, 0, 0).
  ['#ec008c', 'Livretos do Vaticano'],
  // \definecolor{gregoriocolor}{RGB}{229,53,44}, do GregorioTeX.
  ['#e5352c', 'GregorioTeX (gregoriocolor)'],
  ['#b22222', 'Vermelho do Notker'],
  ['#000000', 'Preto'],
] as const

const key = 'notker.colors'
const valid = (color: unknown): color is string =>
  typeof color === 'string' && /^#[0-9a-f]{6}$/.test(color)
function read(): string[] {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? '[]')
    return Array.isArray(saved) ? [...new Set(saved.filter(valid))] : []
  } catch {
    return []
  }
}
export const savedColors = ref(read())
watch(savedColors, (colors) => {
  try {
    localStorage.setItem(key, JSON.stringify(colors))
  } catch {
    // As cores valem só nesta sessão.
  }
})
export const isOfficial = (color: string) => officialColors.some(([value]) => value === color)
export function saveColor(color: string) {
  if (valid(color) && !isOfficial(color) && !savedColors.value.includes(color))
    savedColors.value = [...savedColors.value, color]
}
export const forgetColor = (color: string) =>
  (savedColors.value = savedColors.value.filter((item) => item !== color))
/** Aceita `#EC008C`, `ec008c` e `#e07`. */
export function readColor(text: string) {
  const digits = /^#?([0-9a-f]{6}|[0-9a-f]{3})$/i.exec(text.trim())?.[1].toLowerCase()
  if (!digits) return
  return '#' + (digits.length === 3 ? [...digits].map((d) => d + d).join('') : digits)
}
