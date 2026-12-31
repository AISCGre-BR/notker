export type Point = [number, number]
export type MaestroShape = {type:'circle'} | {type:'text';text:string;at:Point} | {type:'draw';points:Point[]}
export type MaestroDraft = {note:number;color:string;shape:MaestroShape}
export type MaestroMark = {draft:MaestroDraft;active:boolean}
export type MaestroOperation = {type:'add';marks:MaestroDraft[]} | {type:'update';index:number;mark:MaestroDraft} | {type:'remove';index:number} | {type:'clear'}
export type MaestroTool = 'circle'|'text'|'draw'
export const maestroColors = ['#bd2525','#2459b7','#227749','#8353aa','#a15e08','#242424']
export const circlePath = (unit:number) => {
  const r = unit*.9, k = r*.55228475
  return `M${r} 0 C${r} ${k} ${k} ${r} 0 ${r} C${-k} ${r} ${-r} ${k} ${-r} 0 C${-r} ${-k} ${-k} ${-r} 0 ${-r} C${k} ${-r} ${r} ${-k} ${r} 0`
}
export const drawingPath = (points:Point[],unit:number) => points.map(([x,y],i)=>`${i?'L':'M'}${x*unit/100} ${y*unit/100}`).join(' ')
/** A transformação inclui a compressão horizontal da pauta e o zoom atual. */
export function noteAnchor(node: SVGGraphicsElement) {
  const matrix = node.getScreenCTM()
  const unit = Number(node.dataset.maestroUnit), x = Number(node.dataset.maestroX), y = Number(node.dataset.maestroY)
  if (!matrix || !Number.isFinite(unit) || unit<=0 || !Number.isFinite(x) || !Number.isFinite(y)) return
  return {node,unit,x,y,note:Number(node.dataset.note), point(clientX:number,clientY:number):Point {
    const p = new DOMPoint(clientX,clientY).matrixTransform(matrix.inverse())
    const clamp = (v:number) => Math.max(-10000,Math.min(10000,Math.round(v)))
    return [clamp((p.x-x)*100/unit),clamp((p.y-y)*100/unit)]
  }}
}
