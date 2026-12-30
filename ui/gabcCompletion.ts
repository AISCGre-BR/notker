import { nabcContext } from './gabcContext'
import { nabcCatalog, shapeNabc, type Tradition } from './nabc'
import { readUnit } from './nabcEdit'
import { customNeumes, describeNeume, hiddenNeume, matchesNeume } from './neumeNames'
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
export type Completion = { label: string; text: string; caret: number; font?: Tradition; name?: string }
export function gabcCompletions(text: string, start: number, end = start, fonts: Tradition[] = ['gregall', 'grelaon']) {
  const field = nabcContext(text, start)
  if (field) {
    const font = fonts[field.layer]
    if (!font) return {start,end,suggestions: [] as Completion[]}
    const source = text.slice(field.start, field.end)
    const offset = start-field.start
    let from=offset,to=offset
    for(let i=0;i<source.length;) {
      if(/[ /\x60]/.test(source[i])) {i++;continue}
      const unit=readUnit(source,i)
      if(i<offset && offset<=unit.end || i===offset && offset<source.length) {from=i;to=unit.end;break}
      i=unit.end
    }
    const prefix=source.slice(from,offset)
    const codes=[...new Set([...nabcCatalog(font).neumes,...customNeumes.filter(e=>e.font===font).map(e=>e.code)])]
    const suggestions: Completion[]=codes.filter(code=>!hiddenNeume(font,code) && (code.startsWith(prefix)||matchesNeume(font,code,prefix)) && !shapeNabc(code,font,20).unsupported.length)
      .sort((a,b)=>Number(!a.startsWith(prefix))-Number(!b.startsWith(prefix)) || a.length-b.length || a.localeCompare(b))
      .map(code=>({label:code,text:code,caret:code.length,font,name:describeNeume(font,code).name}))
    return {start:field.start+from,end:Math.max(end,field.start+to),suggestions}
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
