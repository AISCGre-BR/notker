// As anotações pertencem à sílaba GABC, mas não fazem parte da letra cantada.
// Os escapes $ protegem os delimitadores; conteúdo verbatim não é interpretado.
import { stripInk } from './ink'
export type LyricAnnotations = {
  lyric: string
  translation: string
  translationEnd: boolean
  above: string
}
export function lyricAnnotations(source: string): LyricAnnotations {
  const result = { lyric: '', translation: '', translationEnd: false, above: '' }
  for (let i = 0; i < source.length;) {
    if (source[i] === '$' && i + 1 < source.length) {
      result.lyric += source.slice(i, i + 2)
      i += 2
      continue
    }
    const literal = /^<(v|sp)>[\s\S]*?<\/\1>/.exec(source.slice(i))
    if (literal) {
      result.lyric += literal[0]
      i += literal[0].length
      continue
    }
    if (source.startsWith('<alt>', i)) {
      const end = source.indexOf('</alt>', i + 5)
      if (end >= 0) {
        result.above += source.slice(i + 5, end)
        i = end + 6
        continue
      }
    }
    if (source[i] === '[') {
      let end = i + 1
      while (end < source.length && source[end] !== ']') end += source[end] === '$' ? 2 : 1
      if (end < source.length) {
        const text = source.slice(i + 1, end)
        if (text === '/') result.translationEnd = true
        else result.translation += text
        i = end + 1
        continue
      }
    }
    result.lyric += source[i++]
  }
  return result
}

export function annotationText(source: string) {
  return stripInk(source).replace(/\$(.)|<[^>]+>/gu, (_, escaped) => escaped ?? '')
}

export function replaceAnnotations(
  lyric: string,
  translation: string,
  above: string,
  translationEnd: boolean,
) {
  return (
    lyric +
    (above ? '<alt>' + above + '</alt>' : '') +
    (translation ? '[' + translation + ']' : '') +
    (translationEnd ? '[/]' : '')
  )
}
