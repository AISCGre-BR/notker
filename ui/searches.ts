// Últimas buscas no GregoBase, guardadas neste computador.
import { ref } from 'vue'
import { fold } from './actions'

export type Search = { query: string; mode: string }
const key = 'notker.searches'
const limit = 8

const valid = (item: any): item is Search =>
  typeof item?.query === 'string' &&
  typeof item.mode === 'string' &&
  !!(item.query.trim() || item.mode)
function read(): Search[] {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? '[]')
    return Array.isArray(saved) ? saved.filter(valid).slice(0, limit) : []
  } catch {
    return []
  }
}
export const searches = ref(read())
function write(items: Search[]) {
  searches.value = items
  try {
    localStorage.setItem(key, JSON.stringify(items))
  } catch {
    // As buscas valem só nesta sessão.
  }
}

/** A mais nova vem primeiro, sem repetir nem guardar o começo do que se acabou de completar. */
export function addSearch(items: Search[], search: Search): Search[] {
  const next = { query: search.query.trim().replace(/\s+/g, ' '), mode: search.mode }
  if (!valid(next)) return items
  const text = fold(next.query)
  const others = items.filter((item, i) => {
    const old = fold(item.query)
    const partial = i === 0 && !!old && text.startsWith(old)
    return item.mode !== next.mode || (old !== text && !partial)
  })
  return [next, ...others].slice(0, limit)
}
export const rememberSearch = (search: Search) => write(addSearch(searches.value, search))
export const forgetSearches = () => write([])
export const searchLabel = ({ query, mode }: Search) =>
  [query, mode && (mode === 'outro' ? 'outro ou sem modo' : 'modo ' + mode)]
    .filter(Boolean)
    .join(' · ')
