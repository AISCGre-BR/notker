// Seções abertas do painel de aparência. Todas começam fechadas, e a escolha fica guardada.
import { ref, watch } from 'vue'
const key = 'notker.sections'
function read(): string[] {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? '[]')
    return Array.isArray(saved) ? saved.filter((name) => typeof name === 'string') : []
  } catch {
    return []
  }
}
export const openSections = ref(read())
watch(openSections, (names) => {
  try {
    localStorage.setItem(key, JSON.stringify(names))
  } catch {
    // A escolha vale só nesta sessão.
  }
})
export function setSection(name: string, open: boolean) {
  if (openSections.value.includes(name) === open) return
  openSections.value = open
    ? [...openSections.value, name]
    : openSections.value.filter((item) => item !== name)
}
