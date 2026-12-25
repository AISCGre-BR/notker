export type SearchHit = { start: number; end: number; match?: RegExpMatchArray }
export function findGabc(text: string, query: string, regex: boolean, ignoreCase: boolean) {
  const hits: SearchHit[] = []
  if (!query) return { hits, error: '' }
  try {
    const pattern = regex ? query : query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    const re = new RegExp(pattern, 'gu' + (ignoreCase ? 'i' : ''))
    for (const match of text.matchAll(re)) {
      const start = match.index!
      hits.push({ start, end: start + match[0].length, match })
    }
    return { hits, error: '' }
  } catch {
    return { hits, error: 'Expressão regular inválida.' }
  }
}
export function replaceGabc(text: string, hits: SearchHit[], replacement: string, regex: boolean) {
  // Os offsets referem-se sempre ao texto antes da edição, inclusive para
  // lookaround e correspondências de comprimento zero.
  let out = '',
    cursor = 0
  for (const hit of hits) {
    const m = hit.match
    const value =
      regex && m
        ? replacement.replace(/\$(\$|&|`|'|<[^>]+>|\d{1,2})/g, (token, key: string) => {
            if (key === '$') return '$'
            if (key === '&') return m[0]
            if (key === '`') return text.slice(0, hit.start)
            if (key === "'") return text.slice(hit.end)
            if (key.startsWith('<')) return m.groups ? (m.groups[key.slice(1, -1)] ?? '') : token
            let n = Number(key)
            if (n > 0 && n < m.length) return m[n] ?? ''
            if (key.length === 2) {
              n = Number(key[0])
              if (n > 0 && n < m.length) return (m[n] ?? '') + key[1]
            }
            return token
          })
        : replacement
    out += text.slice(cursor, hit.start) + value
    cursor = hit.end
  }
  return out + text.slice(cursor)
}
