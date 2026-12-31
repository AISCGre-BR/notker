import type { Score } from './model'
import { paperWidth, textWidth, type SheetLayout } from './layout'
import type { Engraving } from './engraving'

/** Conteúdo editorial da composição de impressão, não eventos musicais. */
export type BookletBlock = { before: number; id: number } & (
  { kind: 'text'; text: string } |
  { kind: 'image'; src: string; width: number; height: number; name: string; percentage: number }
)
export type BookletEntry = { blocks: BookletBlock[]; active: boolean }
export type BookletBlocks = Map<Score, BookletBlock[]>
export type PrintedBlock =
  | { kind: 'text'; text: string; x: number; y: number; size: number }
  | { kind: 'image'; src: string; x: number; y: number; width: number; height: number }

export function wrapBookletText(text: string, width: number, size: number, font: string) {
  const output: string[] = []
  for (const paragraph of text.replace(/\r\n?/g, '\n').split('\n')) {
    let line = ''
    for (const word of paragraph.trim().split(/\s+/)) {
      if (!word) continue
      const candidate = line ? line + ' ' + word : word
      if (textWidth(candidate, size, font) <= width) { line = candidate; continue }
      if (line) { output.push(line); line = '' }
      // URLs ou palavras longas também precisam caber na área imprimível.
      for (const char of word) {
        if (line && textWidth(line + char, size, font) > width) { output.push(line); line = '' }
        line += char
      }
    }
    output.push(line)
  }
  return output
}

/** Dados JPEG locais e autocontidos. Imagem sem transparência na folha branca. */
export async function bookletImage(file: File) {
  if (!file.type.startsWith('image/') || file.size > 16 * 1024 * 1024)
    throw new Error('Escolha uma imagem de até 16 MB.')
  const url = URL.createObjectURL(file)
  try {
    const image = new Image()
    image.src = url
    await image.decode()
    if (!image.naturalWidth || !image.naturalHeight) throw new Error('Imagem inválida.')
    const scale = Math.min(1, 2400 / Math.max(image.naturalWidth, image.naturalHeight))
    const canvas = document.createElement('canvas')
    canvas.width = Math.max(1, Math.round(image.naturalWidth * scale))
    canvas.height = Math.max(1, Math.round(image.naturalHeight * scale))
    const ctx = canvas.getContext('2d')
    if (!ctx) throw new Error('Não foi possível preparar a imagem.')
    ctx.fillStyle = '#ffffff'
    ctx.fillRect(0, 0, canvas.width, canvas.height)
    ctx.drawImage(image, 0, 0, canvas.width, canvas.height)
    const src = canvas.toDataURL('image/jpeg', 0.94)
    if (!src.startsWith('data:image/jpeg;base64,')) throw new Error('Não foi possível preparar a imagem.')
    return { kind: 'image' as const, src, width: canvas.width, height: canvas.height, name: file.name, percentage: 70 }
  } finally { URL.revokeObjectURL(url) }
}

/** A fronteira inclui a clave inicial mesmo quando ela não tem coluna própria. */
export function bookletBefore(row: SheetLayout['systems'][number]) {
  return Math.min(row.columns[0]?.index ?? 0, row.clefGroup ?? Infinity)
}
export function bookletImageSize(block: Extract<BookletBlock, {kind:'image'}>, space: number, maxHeight = Infinity) {
  const ratio = block.width / block.height
  const width = Math.min(space * block.percentage / 100, maxHeight * ratio)
  return { width, height: width / ratio }
}
export type BookletTool = 'text' | 'image'
export type EditorBookletGap = { before: number; row: number; x: number; y: number; width: number; height: number }
export type EditorBookletBlock = { id: number; x: number; y: number; width: number; height: number; items: PrintedBlock[] }

/** Projeção editorial: desloca sistemas inteiros, sem mudar índices da música.
 * Os alvos temporários da ferramenta também reservam espaço, nunca sobre notas. */
export function editorBookletLayout(
  base: SheetLayout, style: Engraving, blocks: BookletBlock[], choosing: boolean, allowFirst: boolean,
) {
  const unit = base.width / 210
  const space = base.width - 2 * base.margin
  const gaps: EditorBookletGap[] = []
  const placed: EditorBookletBlock[] = []
  const firstCount = base.initial ? Math.max(1, Number(style.initialLines)) : 1
  let offset = 0, topOffset = 0
  const systems = base.systems.map((row, index) => {
    const before = bookletBefore(row)
    const entries = blocks.filter(b => b.before === before)
    const valid = index >= firstCount || (index === 0 && (allowFirst || entries.length > 0))
    if (valid) {
      // Na primeira pauta, o conteúdo antecede também o título e a capitular.
      let y = (index === 0 ? base.margin : row.y - row.ascent) + offset
      const start = y
      for (const block of entries) {
        y += 2 * unit
        const blockTop = y
        const items: PrintedBlock[] = []
        if (block.kind === 'text') {
          const size = 3.8 * unit
          for (const text of wrapBookletText(block.text, space, size, style.textFont)) {
            items.push({ kind:'text', text, x:base.margin, y:y + size, size })
            y += size * 1.42
          }
        } else {
          const {width, height} = bookletImageSize(block, space)
          items.push({kind:'image', src:block.src, x:(base.width-width)/2, y, width, height})
          y += height
        }
        placed.push({id:block.id, x:base.margin, y:blockTop, width:space, height:y-blockTop, items})
        y += 2 * unit
      }
      if (choosing) {
        const height = 8 * unit
        gaps.push({before, row:index+1, x:base.margin, y:y + unit, width:space, height})
        y += height + 2 * unit
      }
      offset += y - start
      if (index === 0) topOffset = offset
    }
    return {...row, y:row.y+offset}
  })
  return {
    sheet: {...base, systems, initialY:base.initialY+topOffset, modeY:base.modeY+topOffset,
      headings:base.headings.map(h=>({...h,y:h.y+topOffset})),
      height:Math.ceil(base.height + offset * paperWidth / base.width)},
    gaps, blocks:placed,
  }
}
