import { lineGap, type SheetLayout } from './layout'
import { alignment, shapeNabc, tradition, traditions, type NabcTool } from './nabc'
import { plainText, type Score, type Operation } from './model'
import type { Engraving } from './engraving'

type System = SheetLayout['systems'][number]
type Column = System['columns'][number]
type Address = { group: number; segment: number; index?: number }
export type NabcInsertion = Extract<Operation,{type:'insertNabc'}>

export function insertionAt(score: Score, style: Engraving, tool: NabcTool, address: Address): NabcInsertion {
  const {group,segment,index} = address
  const field = score.groups[group].segments![segment]
  return {
    type:'insertNabc', group, segment,
    layer: tradition(score, style, 0) === tool.font ? 0 : 1,
    code:tool.code,
    split:tool.split && index !== undefined && index > field.first ? index : null,
  }
}

export function selectionAddress(score:Score, group:number, index:number) {
  const segment = score.groups[group]?.segments?.findIndex(s=> index>=s.first && index<s.first+s.count)
  if(segment !== undefined && segment>=0) return {group,segment,index}
}

type Slot = Address & { x:number; y:number; end:number; start:number; col:Column }

// As coordenadas incluem justificação e compressão da pauta. No pes, a altura do
// ponteiro desempata as duas notas que compartilham a mesma coluna.
export function nabcSlots(sheet:SheetLayout,score:Score) {
  return sheet.systems.map(row=>{
    const slots:Slot[]=[]
    for (const col of row.columns) {
      const group=score.groups[col.index]
      const notes=col.glyphs.filter(g=>g.symbol.kind==='note')
      let offset=0
      for(const [segment,s] of (group?.segments??[]).entries()){
        const first=notes[offset],last=notes[offset+s.count-1]
        const common={group:col.index,segment,col}
        if(!s.count && ((group.lyric && !group.symbols.length) || s.fields.some(Boolean))){
          const x=col.x+(first?.x??last?.x??0)*row.stretch
          slots.push({...common,x,y:row.lyricY,start:x,end:x})
        }
        if(first && last && s.count){
          const start=col.x+first.x*row.stretch
          const end=col.x+last.x*row.stretch
          for(let j=0;j<s.count;j++){
            const g=notes[offset+j]
            slots.push({...common,start,end,index:s.first+j,x:col.x+g.x*row.stretch,y:g.y})
          }
        }
        offset+=s.count
      }
    }
    return {row,slots}
  })
}

function nearest(slots:Slot[],x:number,y:number) {
  let distance=Infinity
  let hit:Slot|undefined
  for(const slot of slots){
    const dx=Math.abs(slot.x-x)
    if(dx>Math.max(1.5*lineGap,slot.col.textLeft,slot.col.textRight)) continue
    const d=dx+Math.min(lineGap,Math.abs(slot.y-y))*0.2
    if(d<distance){hit=slot;distance=d}
  }
  return hit
}

export function previewNabc(targets:ReturnType<typeof nabcSlots>,score:Score,style:Engraving,tool:NabcTool,x:number,y:number) {
  for(const {row,slots} of targets){
    const localY=y-row.y
    if(row.nabcY===undefined || localY< -row.ascent || localY>row.lyricY+row.below+lineGap*.4 || x<row.left || x>row.right) continue
    const slot=nearest(slots,x,localY)
    if(!slot) continue
    const operation=insertionAt(score,style,tool,slot)
    const {group,segment,layer,split}=operation
    const s=score.groups[group].segments![segment]
    const prior=split===null ? s.fields[layer]??'' : ''
    const size=lineGap*style.nabcSize/100
    const run=shapeNabc(prior+tool.code,tool.font,size)
    const center=((split===null?slot.start:slot.x)+slot.end)/2
    const offset=alignment(style,tool.font)==='neume'?run.bodyCenter:run.center
    const lyric=plainText(score.groups[group].lyric)
    const hint=[traditions[tool.font],tool.code,lyric || 'Grupo '+(group+1),
      split!==null?'Novo segmento na nota '+(split+1):'Segmento '+(segment+1)].join(' · ')
    return {operation, index:slot.index, first:split??s.first, end:s.first+s.count,run,size,
      x:center-offset*row.stretch,y:row.y+row.nabcY,stretch:row.stretch,hint}
  }
}
