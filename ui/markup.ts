import { lyricAnnotations } from './annotations'
import { stripInk } from './ink'
export const formats = {
  b: 'Negrito',
  i: 'Itálico',
  e: 'Elisão',
  c: 'Cor da rubrica',
  ul: 'Sublinhado',
  sc: 'Versalete',
}
export const lyricSymbols: Record<string, string> = {
  'V/': '℣',
  'R/': '℟',
  'A/': 'Ⱥ',
  "'oe": 'œ́',
  "'ae": 'ǽ',
  '+': '†',
  '*': '∗',
}
/** Troca `<sp>V/</sp>` por ℣, para ler e escrever a letra como texto. */
export const symbolsShown = (source: string) =>
  source.replace(/<sp>([^<]+)<\/sp>/g, (code, key) => lyricSymbols[key] ?? code)
export const symbolsTyped = (text: string) =>
  Object.entries(lyricSymbols).reduce(
    (now, [key, symbol]) => now.replaceAll(symbol, /[+*]/.test(key) ? key : '<sp>' + key + '</sp>'),
    text,
  )
export type Tag = keyof typeof formats
export type LyricRun = {
  text: string
  bold: boolean
  italic: boolean
  elision?: boolean
  color: boolean
  underline: boolean
  small: boolean
}

export const dotted = ['V/', 'R/', 'A/']
export function formatLyric(
  value: string,
  start: number,
  end: number,
  key: string,
  dot = false,
) {
  const tag = Object.hasOwn(formats, key)
  if (tag && start === end) {
    start = 0
    end = value.length
  }
  const before = value.slice(0, start),
    after = value.slice(end),
    content = value.slice(start, end)
  const open = '<' + key + '>',
    close = '</' + key + '>'
  let replacement: string
  if (!tag) replacement = key === '+' || key === '*' ? key : '<sp>' + key + '</sp>'
  else if (content.startsWith(open) && content.endsWith(close)) {
    const inside = content.slice(open.length, -close.length)
    return { value: before + inside + after, start, end: start + inside.length }
  } else if (before.endsWith(open) && after.startsWith(close))
    return {
      value: before.slice(0, -open.length) + content + after.slice(close.length),
      start: start - open.length,
      end: end - open.length,
    }
  else replacement = open + content + close
  if (dot && dotted.includes(key) && !after.startsWith('.')) replacement += '.'
  const cursor = start + replacement.length
  return {
    value: before + replacement + after,
    start: tag ? start + open.length : cursor,
    end: tag ? cursor - close.length : cursor,
  }
}

// As marcas de texto podem começar em uma sílaba e terminar em outra.
// Só os atributos conhecidos chegam ao SVG, sempre como texto.
/**
 * Separa ℣, ℟ e Ⱥ, com o ponto que os acompanha, do restante da letra. O espaço seguinte vai com
 * o texto. Se não houver texto, fica com o símbolo: sozinho, alguns leitores de SVG o ignoram.
 */
export function splitSymbols(text: string) {
  return text
    .split(/([℣℟Ⱥ]\.?(?: +(?=[℣℟Ⱥ]|$))?)/)
    .filter(Boolean)
    .map((part) => ({ text: part, symbol: /^[℣℟Ⱥ]/.test(part) }))
}

export function lyricRuns(raw: string, active: Set<Tag>) {
  const runs: LyricRun[] = []
  const text = stripInk(lyricAnnotations(raw).lyric)
    .replace(/<sp>([^<]+)<\/sp>/g, (_, key) => lyricSymbols[key] ?? key)
    .replace(/[{}]/g, '')
    .replace(/\+/g, '†')
    .replace(/\*/g, '∗')
  for (const part of text.split(/(<[^>]+>)/g)) {
    const tag = /^<(\/?)(b|i|e|c|ul|sc)>$/.exec(part)
    if (tag) {
      if (tag[1]) active.delete(tag[2] as Tag)
      else active.add(tag[2] as Tag)
      continue
    }
    if (!part || part.startsWith('<')) continue
    for (const segment of active.has('sc') ? part.split(/(\p{Ll}+)/u) : [part]) {
      if (!segment) continue
      const small = active.has('sc') && /\p{Ll}/u.test(segment)
      runs.push({
        text: small ? segment.toUpperCase() : segment,
        small,
        bold: active.has('b'),
        ...(active.has('e') && { elision: true }),
        italic: active.has('i') || active.has('e'),
        color: active.has('c'),
        underline: active.has('ul'),
      })
    }
  }
  return runs
}
