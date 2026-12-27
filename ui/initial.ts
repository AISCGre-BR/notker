// A capitular é a primeira letra da peça. No GABC, ela continua dentro da sílaba.
import { bareLyric, withLyric } from './textInk'

const first = /^((?:<(?!sp>|v>)[^>]*>|[{}])*)(\p{L})/u
/** A letra como foi escrita. Um sinal como `<sp>'ae</sp>` só se muda na sílaba. */
export const initialLetter = (source: string) => first.exec(bareLyric(source))?.[2]
export const withInitialLetter = (source: string, letter: string) =>
  withLyric(
    source,
    bareLyric(source).replace(first, (_, tags) => tags + letter),
  )
