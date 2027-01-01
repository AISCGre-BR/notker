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
/** O ~ do GABC é uma ligadura; no editor de letra inteira, ~ ainda representa
 * espaço interno. Use símbolos distintos para preservar também os arcos explícitos. */
export const lyricTies = {
  '~': { symbol: '‿', label: 'Ligadura de elisão' },
  ut: { symbol: '⌣', label: 'Ligadura inferior' },
  ot: { symbol: '⌢', label: 'Ligadura superior' },
  dt: { symbol: '⌢⌣', label: 'Ligadura dupla' },
}
export type Tie = 'auto' | 'undertie' | 'overtie' | 'doubletie' | 'tilde'
const tieStyles: Record<string, Tie> = { '~': 'auto', ut: 'undertie', ot: 'overtie', dt: 'doubletie', math: 'tilde' }

/** Troca os caracteres especiais por seus símbolos para editar a letra inteira. */
export const symbolsShown = (source: string) =>
  source.replace(/<sp>([^<]+)<\/sp>|\$?~/g, (code, key) =>
    key === undefined ? lyricTies['~'].symbol
      : key === '~' ? '∼' : (lyricTies[key as keyof typeof lyricTies]?.symbol ?? lyricSymbols[key] ?? code),
  )
export const symbolsTyped = (text: string) =>
  Object.entries({ ...lyricSymbols, dt: lyricTies.dt.symbol, ot: lyricTies.ot.symbol, ut: lyricTies.ut.symbol })
    .reduce(
      (now, [key, symbol]) => now.replaceAll(symbol, /[+*]/.test(key) ? key : '<sp>' + key + '</sp>'),
      text,
    ).replaceAll(lyricTies['~'].symbol, '~').replaceAll('∼', '<sp>~</sp>')
export type Tag = keyof typeof formats
export type LyricRun = {
  text: string
  bold: boolean
  italic: boolean
  elision?: boolean
  tie?: Tie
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
  if (!tag) replacement = key === '+' || key === '*' || key === '~' ? key : '<sp>' + key + '</sp>'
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
    .replace(/<sp>([^<]+)<\/sp>/g, (code, key) => ['ut', 'ot', 'dt', '~'].includes(key) ? code : lyricSymbols[key] ?? key)
    .replace(/[{}]/g, '')
    .replace(/\+/g, '†')
    .replace(/\*/g, '∗')
  for (const part of text.split(/(<v>[\s\S]*?<\/v>|<sp>(?:ut|ot|dt|~)<\/sp>|<[^>]+>|\$?~)/g)) {
    const tie = tieStyles[part === '<sp>~</sp>' ? 'math' : part === '~' || part === '$~' ? '~' : /^<sp>(ut|ot|dt)<\/sp>$/.exec(part)?.[1] ?? '']
    if (tie) {
      runs.push({ text: tie === 'tilde' ? '∼' : '~', tie, small: active.has('sc'), bold: active.has('b'),
        italic: active.has('i') || active.has('e'), ...(active.has('e') && { elision: true }),
        color: active.has('c'), underline: active.has('ul') })
      continue
    }
    const tag = /^<(\/?)(b|i|e|c|ul|sc)>$/.exec(part)
    if (tag) {
      if (tag[1]) active.delete(tag[2] as Tag)
      else active.add(tag[2] as Tag)
      continue
    }
    const content = part.startsWith('<v>') && part.endsWith('</v>') ? part.slice(3, -4) : part
    if (!content || content.startsWith('<')) continue
    for (const segment of active.has('sc') ? content.split(/(\p{Ll}+)/u) : [content]) {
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
  active.delete('e')
  return runs
}

/** Escala comum à medida e ao desenho. */
export const lyricScale = (run: LyricRun) => run.small ? 0.8 : run.elision ? 0.9 : 1
