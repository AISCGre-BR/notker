import { ref, watchEffect } from 'vue'
import messages from './languages.json'

const languages = ['pt-BR', 'en', 'it'] as const
type Language = (typeof languages)[number]
function preferredLanguage() {
  try {
    return localStorage.getItem('notker.language')
  } catch {
    return null
  }
}
const preferred = preferredLanguage()
export const language = ref<Language>(languages.find((id) => id === preferred) ?? 'pt-BR')
watchEffect(() => {
  if (typeof document !== 'undefined' && document.documentElement)
    document.documentElement.lang = language.value
  try {
    localStorage.setItem('notker.language', language.value)
  } catch {
    /* sessão privada */
  }
})
const catalog: Record<string, string[]> = messages
export function t(label: string) {
  if (language.value === 'pt-BR') return label
  if (!Object.hasOwn(catalog, label)) return label
  return catalog[label][language.value === 'en' ? 0 : 1]
}
