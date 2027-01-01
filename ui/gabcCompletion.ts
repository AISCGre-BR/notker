import { nabcContext } from './gabcContext'
import { type Tradition } from './nabc'
import { describeNeume, hiddenNeume, matchesNeume, neumeCodes } from './neumeNames'
// Sugestões de sintaxe; não modificam o código até a escolha explícita.
const headers = [
  'name',
  'office-part',
  'mode',
  'mode-modifier',
  'mode-differentia',
  'annotation',
  'author',
  'book',
  'occasion',
  'language',
  'transcriber',
  'manuscript',
  'manuscript-reference',
  'score-copyright',
  'gabc-copyright',
  'commentary',
  'staff-lines',
  'nabc-lines',
  'oriscus-orientation',
]
const tags = [
  '<alt></alt>',
  '<nlba></nlba>',
  '<b></b>',
  '<i></i>',
  '<c></c>',
  '<ul></ul>',
  '<sc></sc>',
  '<e></e>',
  '<eu></eu>',
  '<clear/>',
  '<sp></sp>',
  '<sp>ut</sp>',
  '<sp>ot</sp>',
  '<sp>dt</sp>',
]
const directives = [
  '[cs:]',
  '[cn:]',
  '[oll:0;2mm]',
  '[ull:0;2mm]',
  '[nocustos]',
  '[ob:1;10mm]',
  '[ocb:1;10mm]',
  '[ocba:1;10mm]',
]
export type Completion = {
  label: string
  text: string
  caret: number
  font?: Tradition
  name?: string
}
export function gabcCompletions(
  text: string,
  start: number,
  end = start,
  fonts: Tradition[] = ['gregall', 'grelaon'],
) {
  const field = nabcContext(text, start)
  if (field) {
    const font = fonts[field.layer]
    if (!font) return { start, end, suggestions: [] as Completion[] }
    const before = text.slice(field.start, start)
    const prefix = /[^ /\x60]*$/.exec(before)![0]
    const from = start - prefix.length
    const codes = neumeCodes(font)
    const suggestions: Completion[] = codes
      .filter(
        (code) =>
          !hiddenNeume(font, code) && (code.startsWith(prefix) || matchesNeume(font, code, prefix)),
      )
      .sort(
        (a, b) =>
          Number(!a.startsWith(prefix)) - Number(!b.startsWith(prefix)) ||
          a.length - b.length ||
          a.localeCompare(b),
      )
      .slice(0, 50)
      .map((code) => ({
        label: code,
        text: code,
        caret: code.length,
        font,
        name: describeNeume(font, code).name,
      }))
    return { start: from, end, suggestions }
  }
  const before = text.slice(0, start)
  const delimiter = /(?:^|\n)\s*%%+\s*(?:\n|$)/.exec(before)
  const line = before.slice(before.lastIndexOf('\n') + 1)
  let prefix = '',
    choices: string[] = []
  if (!delimiter) {
    prefix = /^\s*([\w-]*)$/.exec(line)?.[1] ?? ''
    if (/^\s*[\w-]*$/.test(line)) choices = headers.map((k) => k + ': ;')
  } else {
    const partial = /(?:<\/?[\w-]*|\[[\w-]*|\/[\[]?[-\d.]*)$/.exec(line)
    prefix = partial?.[0] ?? ''
    const body = before.slice(delimiter.index + delimiter[0].length)
    const music = body.lastIndexOf('(') > body.lastIndexOf(')')
    if (prefix.startsWith('<')) choices = tags
    else if (prefix.startsWith('[')) choices = music ? directives : ['[]', '[/]']
    else if (prefix.startsWith('/')) choices = ['/0', '/!', '//', '/[1]']
    else
      choices = music
        ? [...directives, 'z', 'z+', 'z-', 'Z', 'Z+', 'Z-', '/[1]']
        : [...tags, '[]', '[/]']
  }
  const suggestions: Completion[] = choices
    .filter((c) => c.startsWith(prefix))
    .map((c) => {
      let caret = c.length
      if (c.includes('></')) caret = c.indexOf('>') + 1
      else if (c === '[]' || c.endsWith(':]') || c.endsWith(': ;')) caret--
      return { label: c, text: c, caret }
    })
  return { start: start - prefix.length, end, suggestions }
}
