<script setup lang="ts">
import MaestroInk from './MaestroInk.vue'
import type { MaestroDraft } from './maestro'
import { editorBookletLayout, type BookletBlock, type BookletTool } from './booklet'
import { language, t as translate } from './i18n'
import { computed, inject, ref, shallowRef, watch, onMounted, onBeforeUnmount, type VNode } from 'vue'
import { pitchedSigns } from './summary'
import { bracketPath } from './brackets'
import { choralSign, fixedLedger, nabcChoral } from './noteExtras'
import { nabcSlots, previewNabc, type NabcInsertion } from './nabcInsertion'
import { layerColor, traditions, type NabcTool } from './nabc'
import Inspector from './Inspector.vue'
import CommentMarker from './CommentMarker.vue'
import Clef from './Clef.vue'
import Glyph from './Glyph.vue'
import { accidentals, baseline, clefFlatOffset, clefWidth, custos, fontSize, hollowInk, noteWidth } from './greciliae'
import {
  type SheetLayout,
  type Transcription,
  createLayoutCache,
  layout,
  lineGap,
  paperWidth,
  previewGlyphs,
  rowVisualKey,
  staffY,
  textFamily,
} from './layout'
import { splitSymbols, lyricScale, type LyricRun } from './markup'
import { useNabcDrag } from './useNabcDrag'
import { useMarquee } from './useMarquee'
import { useViewportRows } from './viewportRows'
import { useNoteDrag, type PreviewStep, nearestNote } from './useNoteDrag'
import { defaults, type Engraving } from './engraving'
import {
  pitchNames,
  positions,
  simpleShapes,
  type Insertion,
  type Score,
  signs,
  type Tool,
  type Range,
  type ContextTarget,
  type Action,
  type Operation,
  type MusicSymbol,
  groupControls,
} from './model'
import { breakSlot, slotsFor, snap } from './insertion'
import { breakSide, staffLetters } from './preferences'
import { eraseKey, readEraseKey, type EraseTarget } from './eraser'
import type { SheetText, SheetTextTarget } from './textStyles'
import { between, frames, groupOf, noteKey, pickedNotes, type Box, type PickMode } from './selection'

const props = defineProps<{
  score: Score
  maestro?: MaestroDraft[]
  booklet?: BookletBlock[]
  bookletTool?: BookletTool
  bookletBefore?: number
  bookletSelected?: number
  bookletFirst?: boolean
  selected: number
  selectedBar?: MusicSymbol
  /** Chaves dos elementos selecionados, quando não são só notas seguidas. */
  elements?: string[]
  erasing?: boolean
  /** Cada clique escolhe onde escrever acima da pauta. */
  writing?: boolean
  /** Mão ou zoom: a folha só é vista, e nada nela responde ao clique. */
  viewing?: boolean
  /** Só a folha principal tem uma moldura rolável para a navegação. */
  navigationSurface?: boolean
  zoom: number
  inspect: boolean
  tool?: Tool
  nabcTool?: NabcTool
  anchor?: number
  range?: Range
  highlight?: Range
  matches?: Set<number>
  paletteDrag?: Action
  inline?: number
  previewStep?: PreviewStep
  engraving?: Engraving
  printLayout?: SheetLayout
  exportFont?: string
  exportTextFont?: string
  /** Convite para dar título, só na janela principal. */
  titleHint?: boolean
}>()
const emit = defineEmits<{
  select: [index: number]
  bookletGap: [before: number]
  bookletSelect: [id: number]
  bookletGaps: [before: number[]]
  bookletMissing: [missing: boolean]
  shift: [index: number, delta: number]
  hint: [text: string]
  error: [message: string]
  lyric: [group: number]
  context: [target: ContextTarget]
  nabc: [op: Operation]
  span: [first: number, last: number]
  pick: [keys: string[], how: PickMode]
  dropAction: [index: number, action: Action]
  title: [role?: SheetTextTarget['role']]
  /** Capitular, modo ou cabeçalho: abre o menu dele. */
  text: [target: SheetTextTarget]
  above: [group: number, note?: number, chord?: boolean]
  translation: [group: number]
  comment: [group: number]
  insert: [slot: Insertion]
  insertNabc: [op: NabcInsertion, index?: number]
  hover: [slot?: Insertion]
  cancel: []
  /** Clique fora da pauta com uma ferramenta de inserção. */
  miss: []
  erase: [target: EraseTarget]
  bar: [bar: { group: number; ordinal: number; symbol: MusicSymbol }]
}>()
const svg = ref<SVGSVGElement>()
// Em navegação, a superfície de cabeçalho começa em (0, 0) e conserva
// a mesma matriz da folha. Em edição/exportação é o único SVG.
function bindSvg(value: unknown) {
  svg.value = (value ?? undefined) as SVGSVGElement | undefined
}
const style = computed(() => props.engraving ?? defaults)
const letters = inject(staffLetters,ref(false))
const clean = computed(() => !!props.exportFont || !!props.printLayout)
const tool = computed(() =>
  !props.inspect && !clean.value && style.value.notes ? props.tool : undefined,
)
const insertingNabc = computed(() => !props.inspect && !clean.value ? props.nabcTool : undefined)
const layoutCache = createLayoutCache()
const composition = computed(() => {
  const blocks = clean.value ? [] : props.booklet ?? []
  const choosing = !clean.value && !props.inspect && !!props.bookletTool
  const base = props.printLayout ?? layout(props.score, style.value,
    !!tool.value || props.inline !== undefined, undefined, insertingNabc.value,
    new Set(blocks.map(b=>b.before)), clean.value ? undefined : layoutCache)
  return blocks.length || choosing
    ? editorBookletLayout(base, style.value, blocks, choosing, !!props.bookletFirst)
    : { sheet:base, gaps:[], blocks:[] }
})
const sheet = computed(()=>composition.value.sheet)
// Só a vista de navegação pode omitir DOM fora da tela. Seleção de
// retângulo, edição, impressão e exportação ainda precisam da folha inteira.
// Marcações livres podem ultrapassar a altura de qualquer pauta.
const virtualizing = computed(() => !!props.viewing && !clean.value && !props.inspect
  && !props.booklet?.length && !props.bookletTool && !props.maestro?.length
  && sheet.value.systems.length > 6)
const visibleWindow = useViewportRows(svg, sheet, virtualizing, () => props.zoom)

watch(()=>composition.value.gaps.map(g=>g.before),before=>emit('bookletGaps',before),{immediate:true})
watch(()=>!clean.value&&(props.booklet?.length??0)>composition.value.blocks.length,missing=>emit('bookletMissing',missing),{immediate:true})
const side = inject(breakSide, ref('after' as const))
const draggable = computed(
  () => !!props.previewStep && !props.viewing && !props.bookletTool && !props.inspect && !clean.value && !tool.value && !props.erasing && !props.writing && !insertingNabc.value && style.value.notes,
)
// Fora das ferramentas, o clique seleciona um elemento e o clique duplo abre o editor dele.
const editable = computed(
  () => !!props.previewStep && !props.viewing && !props.bookletTool && !props.inspect && !clean.value && !tool.value && !props.erasing && !props.writing && !insertingNabc.value,
)
const erasing = computed(() => !!props.erasing && !props.inspect && !clean.value)
// Cada elemento diz o que é, para a seleção e a borracha. O que se imprime não leva essas marcas.
const marking = computed(() => !props.inspect && !clean.value)
const erasable = (...key: Parameters<typeof eraseKey>) =>
  marking.value ? eraseKey(...key) : undefined
// Os callbacks dos VNodes reaproveitados podem ter sido criados antes da
// última revisão. Endereços (grupo/ordinal) são estáveis enquanto a pauta
// é visualmente igual; sempre resolva o símbolo atual na hora do evento.
const oldControls = new WeakMap<MusicSymbol, { group: number; ordinal: number }>()
const controls = computed(() => {
  const index = new Map<MusicSymbol, { group: number; ordinal: number }>()
  const groups = props.score.groups.map((group, i) => groupControls(group).map((symbol, ordinal) => {
    const place = { group: i, ordinal }
    index.set(symbol, place)
    oldControls.set(symbol, place)
    return symbol
  }))
  return { index, groups }
})
function currentControl(symbol: MusicSymbol) {
  const { index, groups } = controls.value
  const place = index.get(symbol) ?? oldControls.get(symbol)
  const current = place && groups[place.group]?.[place.ordinal]
  return place && current && (current === symbol || JSON.stringify(current) === JSON.stringify(symbol))
    ? { ...place, symbol: current } : undefined
}
function erasableSymbol(group: number, symbol: MusicSymbol) {
  // Com a borracha, as barras já respondem ao clique em pickBar.
  if (!marking.value || symbol.kind === 'note') return
  if (erasing.value && symbol.kind === 'division') return
  const place = controls.value.index.get(symbol)
  return place?.group === group ? eraseKey('control', group, place.ordinal) : undefined
}
function symbolKey(symbol: MusicSymbol) {
  const place = controls.value.index.get(symbol)
  return place && erasableSymbol(place.group, symbol)
}
const symbolRuns = (runs: LyricRun[]) =>
  runs.flatMap((run) => splitSymbols(run.text).map((part) => ({ ...run, ...part })))
const rubricInk = () => style.value.rubricColor === style.value.textColor ? '#b22222' : style.value.rubricColor
function lyricAttrs(part: LyricRun & { symbol?: boolean }, size: number) {
  return {
    'font-weight': part.bold ? 'bold' : undefined,
    'font-style': part.italic ? 'italic' : undefined,
    'text-decoration': part.underline ? 'underline' : undefined,
    'font-size': lyricScale(part) !== 1 ? size * lyricScale(part) : undefined,
    fill: part.symbol ? style.value.symbolColor : part.color ? rubricInk() : undefined,
  }
}
const ancient = useNabcDrag(
  computed(() => !!props.previewStep && !props.viewing && !props.bookletTool && !props.inspect && !clean.value && !tool.value && !props.erasing && !props.writing && !insertingNabc.value),
  (op) => emit('nabc', op),
)
const { preview: moving } = ancient
// Com Ctrl ou Shift, o gesto é da seleção.
const combined = (event: MouseEvent) => event.ctrlKey || event.metaKey || event.shiftKey
function ancientDown(event: PointerEvent, group: number, item: Transcription) {
  if (combined(event)) return
  const current = rowsByElement.value.columns.get(group)?.runs.find(r =>
    r.segment === item.segment && r.layer === item.layer)
  if (current) ancient.down(event, group, current)
}
function ancientClick(event: MouseEvent, group: number, item: Transcription) {
  if (!editable.value || combined(event)) return
  const unit = ancient.click(event)?.unit
  if (unit === undefined) return
  pivot = eraseKey('nabc', group, item.segment, item.layer, unit)
  emit('pick', [pivot], 'set')
}
function ancientMenu(event: MouseEvent, group: number, item: Transcription) {
  const selected = ancient.click(event)
  if (selected)
    context(event, group, item.first, undefined, {
      segment: item.segment,
      layer: item.layer,
      unit: selected.unit,
    })
}
const drag = useNoteDrag(
  svg,
  sheet,
  props,
  draggable,
  (index, delta) => {
    if (delta) emit('shift', index, delta)
    else emit('select', index)
  },
  (message) => emit('error', message),
)
const { target, gesture, invalid, projection } = drag
const marquee = useMarquee(
  svg,
  sheet,
  (keys, start) => emit('pick', keys, combined(start) ? 'add' : 'set'),
  clicked,
)
const { area } = marquee
const barKey = computed(() => props.selectedBar && symbolKey(props.selectedBar))
/** O que está selecionado, com o que o retângulo já tocou. */
const shown = computed(() => {
  const now = props.elements ?? []
  const { touched } = marquee
  if (!touched.value) return now
  return adding.value ? [...now, ...touched.value] : touched.value
})
/** Com Ctrl ou Shift, o retângulo acrescenta. Sem eles, começa outra seleção. */
const adding = ref(false)
const shownNotes = computed(() => new Set(pickedNotes(shown.value)))
function included(index: number) {
  const span = marquee.touched.value && !adding.value ? undefined : (props.highlight ?? props.range)
  return shownNotes.value.has(index) || (!!span && index >= span.first && index <= span.last)
}
// As notas e as barras têm o contorno próprio. Os demais elementos ganham uma caixa.
const boxes = shallowRef<Box[]>([])
watch(
  [shown, barKey, sheet, svg, marking, () => props.viewing],
  () => {
    const keys = new Set(shown.value.filter((key) => !key.startsWith('note:')))
    if (barKey.value && props.selectedBar?.kind === 'break') keys.add(barKey.value)
    if (svg.value && keys.size && marking.value)
      boxes.value = frames(svg.value, keys).map(({ box }) => box)
    else if (boxes.value.length) boxes.value = []
  },
  { flush: 'post', immediate: true },
)
/** Elemento sob o ponteiro no último clique, e aquele de onde Shift + clique parte. */
let pressed: string | undefined
let pivot: string | undefined
function keyAt(event: MouseEvent) {
  const key = (event.target as Element).closest('[data-erase]')?.getAttribute('data-erase')
  if (key && !key.startsWith('note:')) return key
  const matrix = svg.value?.getScreenCTM()
  if (!matrix || !style.value.notes) return
  const { x, y } = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
  const hit = nearestNote(sheet.value, x, y, matrix.d)
  return hit && noteKey(hit.note.index)
}
function clicked(event: PointerEvent) {
  const key = pressed
  if (event.shiftKey) {
    if (key) extendTo(key)
  } else if (!combined(event)) {
    pivot = key
    emit('pick', key ? [key] : [], 'set')
  } else if (key) {
    pivot = key
    emit('pick', [key], 'toggle')
  }
}
function extendTo(key: string) {
  const now = props.elements ?? []
  const from = now.length
    ? pivot && now.includes(pivot)
      ? pivot
      : now[0]
    : (barKey.value ?? noteKey(props.anchor ?? props.selected))
  pivot = from
  const [a, b] = [readEraseKey(from), readEraseKey(key)]
  if (a.kind === 'note' && b.kind === 'note') return emit('span', a.index, b.index)
  const keys = svg.value ? frames(svg.value).map((f) => f.key) : []
  emit('pick', between(keys, from, key, props.score.groups), 'set')
}
/** Clique duplo: abre o editor do elemento. */
function open(event: MouseEvent) {
  if (!editable.value || !pressed || combined(event)) return
  const target = readEraseKey(pressed)
  switch (target.kind) {
    case 'initial':
      return openText(event, 'initial')
    case 'lyric':
      return emit('lyric', target.group)
    case 'above':
      return emit('above', target.group)
    case 'chord':
      return emit('above', target.group, undefined, true)
    case 'chordNote':
    case 'aboveNote': {
      const group = groupOf(target, props.score.groups)
      if (group !== undefined) emit('above', group, target.index, target.kind === 'chordNote')
      return
    }
    case 'translation':
      return emit('translation', target.group)
    case 'comment':
      return emit('comment', target.group)
    case 'title':
    case 'subtitle':
    case 'commentary':
    case 'mode':
      return emit('title', target.kind)
  }
}
function down(event: PointerEvent) {
  picked = false
  // O botão direito cancela o arrasto de uma nota.
  if (gesture.value && event.button === 2) return drag.down(event)
  // Um gesto que perdeu o seu fim não pode travar os cliques seguintes.
  if (event.button === 0) {
    drag.cancel()
    marquee.cancel()
  }
  if (!editable.value || event.button !== 0 || !event.isPrimary) return
  const element = event.target as Element
  if (element.closest('.title-hint, [data-booklet-block], [data-booklet-insert]')) { pressed=undefined; return }
  // Em janela estreita, a barra de seleção pode deslocar a cifra entre os dois cliques.
  if (event.detail !== 2 || !pressed?.startsWith('chord')) pressed = keyAt(event)
  if (!combined(event)) {
    // O neuma captura o ponteiro e recebe o próprio clique.
    if (element.closest('.nabc')) return
    if (!pressed || pressed.startsWith('note:')) drag.down(event)
    if (gesture.value) {
      pivot = pressed
      return
    }
  }
  adding.value = combined(event)
  marquee.down(event)
}
function up(event: PointerEvent) {
  if (ancient.up(event) || marquee.up(event)) return
  drag.up(event)
}
function lost(event: PointerEvent) {
  ancient.lost(event)
  drag.lost(event)
  marquee.cancel()
}
const menuless = () =>
  tool.value ||
  insertingNabc.value ||
  props.writing ||
  props.bookletTool ||
  props.viewing ||
  gesture.value ||
  area.value ||
  props.inspect ||
  !props.previewStep ||
  clean.value
function textMenu(event: MouseEvent, role: SheetText) {
  if (menuless()) return
  event.stopPropagation()
  event.preventDefault()
  emit('pick', [role], 'set')
  openText(event, role)
}
/** O menu fica abaixo do texto, para que se veja o que muda nele. */
function openText(event: MouseEvent, role: SheetText) {
  const box = svg.value?.querySelector?.(`rect[data-erase="${role}"], text[data-erase="${role}"]`)
  const bottom = box?.getBoundingClientRect().bottom
  emit('text', { role, x: event.clientX, y: bottom === undefined ? event.clientY : bottom + 20 })
}
function context(
  event: MouseEvent,
  group: number,
  index?: number,
  ordinal?: number,
  nabc?: ContextTarget['nabc'],
) {
  if (menuless()) return
  event.stopPropagation()
  event.preventDefault()
  const key = (event.target as Element | undefined)
    ?.closest?.('[data-erase]')
    ?.getAttribute('data-erase')
  emit('context', {
    group,
    index,
    ordinal,
    nabc,
    key: key?.startsWith('note:') ? undefined : (key ?? undefined),
    x: event.clientX,
    y: event.clientY,
    direct: event.type === 'dblclick',
  })
}
function controlMenu(event: MouseEvent, symbol: MusicSymbol) {
  const hit = currentControl(symbol)
  if (hit) context(event, hit.group, undefined, hit.ordinal)
}
let picked = false
/** Escolhe uma barra ou uma quebra de linha. */
function pickBar(event: PointerEvent, symbol: MusicSymbol) {
  if (event.button !== 0 || tool.value || insertingNabc.value || props.bookletTool || props.viewing || props.inspect) return
  // Ctrl ou Shift + clique passa para a seleção.
  if (!props.erasing && combined(event)) return
  const hit = currentControl(symbol)
  if (!hit) return
  // Sem isso, o arrasto de seleção captura o ponteiro e escolhe uma nota.
  event.stopPropagation()
  // O clique que vem depois não pode apagar também a nota mais próxima.
  picked = !!props.erasing
  pivot = pressed = eraseKey('control', hit.group, hit.ordinal)
  emit('bar', hit)
}
function dragOver(event: DragEvent) {
  if (!props.paletteDrag || props.bookletTool) return
  event.preventDefault()
  if (tool.value) preview.value = locate(event)
  else drag.move(event as unknown as PointerEvent)
}
function drop(event: DragEvent) {
  if (!props.paletteDrag || props.bookletTool) return
  event.preventDefault()
  dragOver(event)
  if (tool.value && preview.value) emit('insert', preview.value.slot)
  else if (target.value) emit('dropAction', target.value.note.index, props.paletteDrag)
  clear()
}
function lyricPoint(group: number) {
  const matrix = svg.value?.getScreenCTM()
  if (!matrix) return
  for (const row of sheet.value.systems) {
    const col = row.columns.find((c) => c.index === group)
    if (col)
      return new DOMPoint(col.x, row.y + row.lyricY - sheet.value.textSize / 3).matrixTransform(
        matrix,
      )
  }
}
/** Onde fica, na folha, o texto acima de uma sílaba ou de uma nota dela. */
type AbovePlace = { group: number; note?: number; x: number; y: number; stretch: number }
function abovePlaces(row: SheetLayout['systems'][number]): AbovePlace[] {
  const y = row.y + (row.columns.find((c) => c.aboveY)?.aboveY ?? -row.ascent - sheet.value.textSize * 0.3)
  return row.columns.flatMap((col) => {
    const glyphs = col.glyphs.filter((g) => g.symbol.kind === 'note')
    return glyphs.map((g, i) => ({
      group: col.index,
      // O texto da primeira nota é o da sílaba, `<alt>` no GABC.
      note: g.symbol.kind === 'note' && (i || g.symbol.extras?.some((e) => e.startsWith('[alt:')))
        ? g.symbol.index
        : undefined,
      x: col.x + (g.x - noteWidth / 2) * row.stretch,
      y,
      stretch: row.stretch,
    }))
  })
}
function abovePoint(group: number, note?: number) {
  const matrix = svg.value?.getScreenCTM()
  if (!matrix) return
  for (const row of sheet.value.systems) {
    const place = abovePlaces(row).find((p) => p.group === group && p.note === note)
    if (place) return new DOMPoint(place.x, place.y).matrixTransform(matrix)
  }
}
const spot = shallowRef<AbovePlace>()
function locateAbove(event: MouseEvent) {
  const matrix = svg.value?.getScreenCTM()
  if (!matrix) return
  const { x, y } = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
  let top = -Infinity
  for (const row of sheet.value.systems) {
    const end = row.y + row.lyricY + row.below
    if (y > top && y <= end) {
      const places = abovePlaces(row)
      if (!places.length) return
      return places.reduce((a, b) => (Math.abs(b.x - x) < Math.abs(a.x - x) ? b : a))
    }
    top = end
  }
}
const paperHeight = computed(() => sheet.value.height)
defineExpose({ lyricPoint, abovePoint, paperHeight })

const ancientTargets=computed(()=>nabcSlots(sheet.value,props.score))
const ghost=shallowRef<ReturnType<typeof previewNabc>>()
function locateNabc(event:MouseEvent) {
  if (!insertingNabc.value || !props.previewStep) return
  const matrix=svg.value?.getScreenCTM()
  if(!matrix)return
  const {x,y}=new DOMPoint(event.clientX,event.clientY).matrixTransform(matrix.inverse())
  return previewNabc(ancientTargets.value, props.score,style.value,insertingNabc.value,x,y)
}
watch([drag.description, moving,ghost], ([text, m,hit]) =>
  emit(
    'hint',
    hit ? hit.hint : m ? (m.value ? m.value + ' · Esc cancela' : 'Altura fora do intervalo · soltar cancela') : text,
  ),
)
const projectedGlyphs = computed(() => {
  if (!projection.value || !gesture.value) return
  const index = gesture.value.group
  for (const row of sheet.value.systems) {
    const col = row.columns.find((c) => c.index === index)
    if (col)
      return previewGlyphs(
        col,
        projection.value,
        props.score.lines,
        style.value,
        sheet.value.placement,
      )
  }
})
const targets = computed(() => {
  const groups = tool.value && tool.value in simpleShapes ? props.score.groups : undefined
  return sheet.value.systems.map((row) => ({ row, slots: slotsFor(row, groups) }))
})
const preview = shallowRef<ReturnType<typeof snap>>()

// A geometria de uma pauta só muda com a distribuição. O ponteiro, a
// seleção e os fantasmas não devem reconstruir todos os seus glifos SVG.
// Indexar a projeção (não o modelo musical) também é válido para impressão.
type Row = SheetLayout['systems'][number]
const rowsByElement = computed(() => {
  const notes = new Map<number, Row>()
  const groups = new Map<number, Row>()
  const runs = new Map<Transcription, Row>()
  const rowNotes = new Map<Row, number[]>()
  const columns = new Map<number, Row['columns'][number]>()
  for (const row of sheet.value.systems) {
    const indices: number[] = []
    for (const col of row.columns) {
      groups.set(col.index, row)
      columns.set(col.index, col)
      for (const item of col.runs) runs.set(item, row)
      for (const { symbol } of col.glyphs) {
        if (symbol.kind !== 'note') continue
        notes.set(symbol.index, row)
        indices.push(symbol.index)
      }
    }
    rowNotes.set(row, indices)
  }
  return { notes, groups, runs, rowNotes, columns }
})
// Índices absolutos preservam a identidade da pauta enquanto ela entra e
// sai da janela. A pauta selecionada continua disponível ao scrollIntoView
// do teclado/player; não é preciso montar as pautas entre ela e o viewport.
const renderedRows = computed(() => {
  const rows = sheet.value.systems
  const range = visibleWindow.value
  if (!range) return rows.map((row, index) => ({ row, index }))
  const selected = rowsByElement.value.notes.get(props.selected)
  const control = props.selectedBar && controls.value.index.get(props.selectedBar)
  const bar = props.selectedBar && (rows.find(row => row.forced === props.selectedBar)
    ?? (control && rowsByElement.value.groups.get(control.group)))
  return rows.flatMap((row, index) =>
    (index >= range.first && index < range.end) || row === selected || row === bar
      ? [{ row, index }] : [])
})
// Cada pauta visível tem uma superfície SVG independente durante a
// navegação. Não separe marcas livres, caixas de seleção de elementos ou
// conteúdo editorial: esses casos continuam na superfície convencional.
// A moldura HTML conserva o tamanho integral, sem precisar de um SVG alto
// como a peça inteira no compositor.
const tiled = computed(() => !!props.navigationSurface && virtualizing.value && !!visibleWindow.value
  && !props.elements?.some(key => !key.startsWith('note:'))
  && props.selectedBar?.kind !== 'break'
  && !props.erasing && !props.writing && !tool.value && !insertingNabc.value && !props.paletteDrag)
type Tile = {
  key: string
  header: boolean
  show: boolean
  tiled: boolean
  top: number
  span: number
  rows: { row: Row; index: number }[]
}
const tiles = computed<Tile[]>(() => {
  const current = sheet.value
  const height = current.width * current.height / paperWidth
  if (!tiled.value) return [{ key: 'full', header: true, show: true, tiled: false,
    top: 0, span: height, rows: renderedRows.value }]
  const shown = new Set(renderedRows.value.map(({ index }) => index))
  const header = Math.max(1, current.margin,
    current.initialY + 2 * lineGap, current.modeY + 2 * lineGap,
    ...current.headings.map(line => current.margin + line.y + line.size))
  // As superfícies usam a coordenada musical absoluta (viewBox com origem
  // deslocada); não subtraia a altura da pauta de cada elemento gráfico.
  // O cabeçalho permanece como referência de coordenadas mesmo longe da vista.
  return [{ key: 'header', header: true, show: true, tiled: true,
    top: 0, span: Math.min(header, height), rows: [] },
    ...current.systems.map((row, index) => {
      const top = Math.max(0, row.y - row.ascent - 2 * lineGap)
      const end = Math.min(height, row.y + row.lyricY + row.below + 2 * lineGap)
      return { key: 'row:' + index, header: false, show: shown.has(index), tiled: true,
        top, span: Math.max(1, end - top), rows: [{ row, index }] }
    })]
})
function tileMemo(tile: Tile) {
  // Mantenha os índices das pautas no v-for (também as não montadas).
  // Ao deslocar a janela, apenas as superfícies que entram/saem mudam.
  if (!tile.show) return [false]
  if (!tile.tiled || tile.header) return [{}]
  return [true, tile.top, tile.span, sheet.value.width, props.zoom, ...rowMemo(tile.rows[0].row)]
}
function tilePixels(units: number) {
  return units * paperWidth * props.zoom / (100 * sheet.value.width)
}
// Uma mudança de seleção recalcula apenas assinaturas de índices, não VNodes.
// Um movimento do ponteiro não invalida nem mesmo essas assinaturas.
const rowSelection = computed(() => {
  const signatures = new Map<Row, string>()
  for (const [row, indices] of rowsByElement.value.rowNotes)
    signatures.set(row, indices.filter(included).join(',') + '|' +
      indices.filter(index => props.matches?.has(index)).join(','))
  return signatures
})
// O estilo é reativo e pode mudar sem ganhar outra identidade (ex.: cor).
const styleSnapshot = computed(() => JSON.stringify(style.value))
const maestroSnapshot = computed(() => JSON.stringify(props.maestro ?? []))
const maestroByNote = computed(() => {
  const marks = new Map<number, MaestroDraft[]>()
  for (const mark of props.maestro ?? []) {
    const list = marks.get(mark.note) ?? []
    list.push(mark)
    marks.set(mark.note, list)
  }
  return marks
})
// A posição da pauta fica fora do `v-memo`: uma nota mais alta desloca todas
// as pautas seguintes, que não precisam ser redesenhadas por isso.
const rowElements = new Map<Element, number>()
const keepRow = (vnode: VNode, index: number) => rowElements.set(vnode.el as Element, index)
const dropRow = (vnode: VNode) => rowElements.delete(vnode.el as Element)
watch(
  () => sheet.value.systems.map((row) => row.y).join(),
  () => {
    for (const [element, index] of rowElements) {
      const row = sheet.value.systems[index]
      if (row) element.setAttribute('transform', 'translate(0 ' + row.y + ')')
    }
  },
  { flush: 'post' },
)
// Registrar ouvintes de ponteiro custa caro na WebKitGTK (ver `preparePan`); na
// navegação a folha é só leitura e não registra nenhum.
const pointers = {
  pointerdown: down,
  pointermove: hover,
  pointerup: up,
  pointerleave: leave,
  pointercancel: lost,
  lostpointercapture: lost,
}
function rowMemo(row: Row) {
  // Registre endereços mesmo quando a ferramenta atual não desenha alvos
  // data-erase (por exemplo borracha sobre uma divisão).
  void controls.value
  const { notes, groups, runs } = rowsByElement.value
  const pointed = target.value?.note.index
  const projected = gesture.value && groups.get(gesture.value.group) === row
  const inserting = preview.value?.slot.group
  const nabc = ghost.value
  const nabcMove = moving.value
  return [
    // A chave só atravessa revisões de geometria e contexto iguais.
    // A altura absoluta pode mudar mesmo com a gravura interna intacta.
    rowVisualKey(row), sheet.value.bottom, sheet.value.textSize, props.score.lines,
    clean.value ? props.score : undefined, styleSnapshot.value, language.value,
    clean.value, props.inspect, !!props.viewing, marking.value, erasing.value, editable.value,
    letters.value, props.printLayout, maestroSnapshot.value, props.selectedBar,
    // Estados transitórios afetam somente a própria pauta.
    notes.get(props.selected) === row ? props.selected : undefined,
    pointed !== undefined && notes.get(pointed) === row ? pointed : undefined,
    rowSelection.value.get(row),
    projected ? projection.value : undefined,
    projected ? projectedGlyphs.value : undefined,
    inserting !== undefined && groups.get(inserting) === row ? inserting : undefined,
    nabc && groups.get(nabc.operation.group) === row ? nabc : undefined,
    nabcMove && runs.get(nabcMove.item) === row ? nabcMove : undefined,
  ]
}

function locate(event: MouseEvent) {
  if (!tool.value || (event.target as Element).closest('foreignObject')) return
  const matrix = svg.value?.getScreenCTM()
  if (!matrix) return
  const { x, y } = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
  const shape = tool.value
  if (shape === 'break' || shape === 'ragged') {
    const { systems } = sheet.value
    for (const row of systems) {
      const hit = breakSlot(systems, row, props.score.groups, props.score.lines, x, y, shape, side.value)
      if (hit) return hit
    }
    return
  }
  for (const { row, slots } of targets.value) {
    const hit = snap(row, slots, props.score.lines, x, y, tool.value)
    if (hit) return hit
  }
}
let pointerX = 0
let pointerY = 0
function hover(event: PointerEvent) {
  if (props.viewing) return
  if (ancient.move(event) || marquee.move(event)) return
  pointerX = event.clientX
  pointerY = event.clientY
  if (props.writing) {
    const hit = locateAbove(event)
    if (hit?.group !== spot.value?.group || hit?.note !== spot.value?.note) spot.value = hit
    return
  }
  if (insertingNabc.value) {
    const hit=locateNabc(event)
    if(hit?.operation.group!==ghost.value?.operation.group || hit?.operation.segment!==ghost.value?.operation.segment || hit?.index!==ghost.value?.index) ghost.value=hit
    return
  }
  if (!tool.value) return drag.move(event)
  const hit = locate(event)
  if (hit?.x !== preview.value?.x || hit?.y !== preview.value?.y) preview.value = hit
}
function clear() {
  spot.value = undefined
  ghost.value=undefined
  ancient.cancel()
  preview.value = undefined
  drag.cancel()
}
/** No trackpad, a folha ainda desliza quando vem o clique. Só um arrasto em curso se cancela. */
function scrolled() {
  if (props.viewing) return
  if (moving.value || drag.moving()) return clear()
  leave()
}
function leave() {
  spot.value = undefined
  ghost.value=undefined
  preview.value = undefined
  drag.leave()
}
function place(event: MouseEvent) {
  if (!props.viewing && !props.inspect && !clean.value && !tool.value && !insertingNabc.value && !props.erasing && !props.writing) {
    const target = event.target as Element
    const block=target.closest?.('[data-booklet-block]')
    const gap=target.closest?.('[data-booklet-insert]')
    if (block || props.bookletTool) {
      event.stopPropagation()
      if (block) emit('bookletSelect',Number(block.getAttribute('data-booklet-block')))
      else if (gap) emit('bookletGap',Number(gap.getAttribute('data-booklet-insert')))
      return
    }
  }
  if (props.erasing) {
    if (picked) {
      picked = false
      event.stopPropagation()
      return
    }
    event.stopPropagation()
    const key = (event.target as Element | null)
      ?.closest?.('[data-erase]')
      ?.getAttribute('data-erase')
    if (key) return emit('erase', readEraseKey(key))
    // Perto de uma nota também vale.
    const matrix = svg.value?.getScreenCTM()
    if (!matrix) return
    const p = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
    const hit = nearestNote(sheet.value, p.x, p.y, matrix.d)
    if (hit) emit('erase', { kind: 'note', index: hit.note.index })
    return
  }
  if (props.writing) {
    event.stopPropagation()
    const key = (event.target as Element | null)?.closest?.('[data-erase]')?.getAttribute('data-erase')
    const target = key ? readEraseKey(key) : undefined
    if (target?.kind === 'chord') return emit('above', target.group, undefined, true)
    if (target?.kind === 'above') return emit('above', target.group)
    if (target?.kind === 'aboveNote' || target?.kind === 'chordNote') {
      const group = groupOf(target, props.score.groups)
      if (group !== undefined) return emit('above', group, target.index, target.kind === 'chordNote')
    }
    const hit = locateAbove(event)
    if (hit) emit('above', hit.group, hit.note)
    return
  }
  // O clique pode arredondar os pixels fracionários do movimento do ponteiro.
  const samePoint = Math.abs(event.clientX - pointerX) < 1 && Math.abs(event.clientY - pointerY) < 1
  if(insertingNabc.value) {
    event.stopPropagation()
    const hit=samePoint && ghost.value ? ghost.value : locateNabc(event)
    clear()
    if(hit && props.previewStep) emit('insertNabc',hit.operation,hit.index)
    else if(props.previewStep) emit('miss')
    return
  }
  const hit = samePoint && preview.value ? preview.value : locate(event)
  if (hit) {
    event.stopPropagation()
    clear()
    emit('insert', hit.slot)
  } else if (tool.value && props.previewStep) emit('miss')
}
function cancel(event: MouseEvent) {
  if (area.value) {
    event.preventDefault()
    marquee.cancel()
    return
  }
  if (gesture.value) {
    event.preventDefault()
    drag.cancel()
    return
  }
  if (!tool.value && !insertingNabc.value && !props.writing && !props.bookletTool) return
  event.preventDefault()
  emit('cancel')
}
watch([sheet, tool, () => props.zoom, () => props.viewing], clear)
watch(preview, (hit) => emit('hover', hit?.slot))
onMounted(() => {
  if (clean.value) return
  window.addEventListener('blur', clear)
  window.addEventListener('scroll', scrolled, true)
})
onBeforeUnmount(() => {
  if (clean.value) return
  emit('hint', '')
  window.removeEventListener('blur', clear)
  window.removeEventListener('scroll', scrolled, true)
})
const bottom = computed(() => sheet.value.bottom)
const weight = computed(() => ((lineGap / 13) * style.value.staffWeight) / 100)
const barWidth = lineGap / 16

function division(sign: string) {
  const h = bottom.value
  if (sign === ',?') {
    const x = noteWidth / 2
    const y = lineGap / 2
    return `M0 ${-y}V${y}M${-x * 0.65} ${-y}Q${-x * 1.35} 0 ${-x * 0.65} ${y}M${x * 0.65} ${-y}Q${x * 1.35} 0 ${x * 0.65} ${y}`
  }
  if ([',', '^', '`'].includes(sign)) return `M0 ${-lineGap / 2}v${lineGap}`
  if (/^;[1-8]$/.test(sign)) {
    const center =
      h - [0, 0.75, 0.25, 1.75, 1.25, 2.75, 2.25, 3.75, 3.25][Number(sign[1])] * lineGap
    return `M0 ${center - 0.75 * lineGap}v${1.5 * lineGap}`
  }
  if (sign.startsWith(';')) return `M0 ${(h - 2 * lineGap) / 2}v${2 * lineGap}`
  if (sign === '::') return `M${-noteWidth / 2} 0V${h}M${noteWidth / 2} 0V${h}`
  return 'M0 0V' + h
}
const specialMarks = ['', '\ue000', '\ue001', '\ue00c', '\ue057', '\ue058']
function ledger(y: number) {
  const distance = y < 0 ? -y : y - bottom.value
  return Array.from(
    { length: Math.floor(distance / lineGap) },
    (_, i) => (y < 0 ? -(i + 1) * lineGap : bottom.value + (i + 1) * lineGap) - y,
  )
}
</script>

<template>
  <template v-for="tile in tiles" :key="tile.key" v-memo="tileMemo(tile)">
  <svg
    v-if="tile.show"
    :ref="tile.header ? bindSvg : undefined"
    class="sheet"
    :data-sheet-tile="tile.tiled ? tile.key : undefined"
    :class="{ 'sheet-tile': tile.tiled, erasing, viewing, inspecting: inspect, inserting: tool || insertingNabc || writing, 'inserting-nabc': insertingNabc, dragging: gesture, invalid }"
    v-on="viewing ? {} : pointers"
    @dragover="dragOver"
    @drop="drop"
    @dragleave="leave"
    @click.capture="place"
    @dblclick="open"
    @contextmenu="cancel"
    :style="{
      '--music-font': style.musicFont,
      width: printLayout ? undefined : (paperWidth * zoom) / 100 + 'px',
      height: tile.tiled ? tilePixels(tile.span) + 'px' : undefined,
      '--notker-tile-y': tile.tiled ? tilePixels(tile.top) + 'px' : undefined,
    }"
    :width="printLayout ? sheet.width : paperWidth"
    :height="printLayout ? sheet.height : exportFont ? sheet.height : tile.tiled ? tilePixels(tile.span) : undefined"
    :viewBox="printLayout ? undefined : '0 ' + tile.top + ' ' + sheet.width + ' ' + tile.span"
    :preserveAspectRatio="tile.tiled ? 'none' : undefined"
    :aria-label="tile.header ? score.title : undefined"
    :font-family="textFamily(style.textFont, !!printLayout)"
    :color="style.musicColor"
    fill="currentColor"
    xmlns="http://www.w3.org/2000/svg"
  >
    <template v-if="tile.header">
    <g v-for="block in composition.blocks" :key="'booklet-'+block.id" :data-booklet-block="block.id" class="booklet-block">
      <rect :x="block.x" :y="block.y" :width="block.width" :height="block.height"
        :class="{ 'booklet-selected': bookletSelected===block.id }" class="booklet-hit"/>
      <template v-for="(item,i) in block.items" :key="i">
        <text v-if="item.kind==='text'" :x="item.x" :y="item.y" :font-size="item.size" :fill="style.textColor">{{ item.text }}</text>
        <image v-else :href="item.src" :x="item.x" :y="item.y" :width="item.width" :height="item.height"/>
      </template>
    </g>
    <g v-for="gap in composition.gaps" :key="'gap-'+gap.before" :data-booklet-insert="gap.before" class="booklet-gap">
      <rect :x="gap.x" :y="gap.y" :width="gap.width" :height="gap.height" :rx="lineGap/4"
        :class="{ 'booklet-selected': bookletBefore===gap.before }"/>
      <text text-anchor="middle" :x="gap.x+gap.width/2" :y="gap.y+gap.height*0.65" :font-size="sheet.textSize">
        + {{ translate(bookletTool==='image'?'Adicionar imagem':'Adicionar texto') }}
      </text>
    </g>
    <template v-if="exportFont">
      <component :is="'style'">
        {{
          `@font-face{font-family:${style.musicFont};src:url(${exportFont}) format('truetype')}
        ${exportTextFont}
        .greciliae{font-family:${style.musicFont};fill:currentColor}`
        }}
      </component>
      <rect width="100%" height="100%" fill="white" />
    </template>
    <text
      v-for="line in sheet.headings"
      :key="line.role"
      data-box="Cabeçalho"
      class="heading"
      :data-erase="erasable(line.role)"
      @contextmenu="textMenu($event, line.role)"
      :font-family="textFamily(style[`${line.role}Font`], !!printLayout)"
      :text-anchor="line.role === 'commentary' ? 'end' : 'middle'"
      :font-style="line.role === 'commentary' ? 'italic' : undefined"
      :fill="style[`${line.role}Color`]"
      :x="line.role === 'commentary' ? sheet.width - sheet.margin : sheet.width / 2"
      :y="sheet.margin + line.y"
      :font-size="line.size"
    >
      {{ line.text }}
      <title v-if="editable">{{ translate('Clique duplo para editar o título') }}</title>
    </text>
    <text
      v-if="editable && titleHint && !sheet.headings.length && sheet.systems.length"
      class="title-hint"
      text-anchor="middle"
      :x="sheet.width / 2"
      :y="sheet.margin * 0.6"
      :font-size="lineGap * 1.1"
      @click="emit('title')"
    >
      {{ translate('+ Título') }}
    </text>
    <CommentMarker
      v-if="!clean && sheet.comments.length"
      :comments="sheet.comments"
      :x="sheet.width - sheet.margin"
      :y="sheet.margin / 2"
    />
    <text
      v-if="sheet.annotation && sheet.initialIndex >= 0 && sheet.systems.length"
      :x="sheet.initialX"
      :y="sheet.modeY"
      text-anchor="middle"
      :font-size="sheet.modeSize"
      :fill="style.modeColor"
      :data-box="translate('Modo')"
      :data-erase="erasable('mode')"
      :font-family="textFamily(style.modeFont, !!printLayout)"
    >
      {{ sheet.annotation }}
    </text>
    <text
      v-if="sheet.initial && sheet.systems.length"
      :x="sheet.initialX"
      text-anchor="middle"
      data-box="Inicial"
      :font-family="textFamily(style.initialFont, !!printLayout)"
      :y="sheet.initialY"
      class="syllable"
      :class="{ target: preview?.slot.group === sheet.initialIndex }"
      @contextmenu="textMenu($event, 'initial')"
      :data-erase="erasable('initial')"
      :fill="style.initialColor"
      :font-size="sheet.initialSize"
    >
      {{ sheet.initial }}
    </text>
    <rect
      v-if="marking && sheet.initial && sheet.systems.length"
      class="erase-hit"
      :data-erase="erasable('initial')"
      @contextmenu="textMenu($event, 'initial')"
      :x="sheet.initialX - sheet.initialSize * 0.4"
      :width="sheet.initialSize * 0.8"
      :y="sheet.initialY - sheet.initialSize * 0.74"
      :height="sheet.initialSize * 0.8"
      cursor="pointer"
    />
    <!-- A caixa da capitular cobre o modo, logo acima dela. -->
    <rect
      v-if="marking && sheet.annotation && sheet.initialIndex >= 0 && sheet.systems.length"
      class="erase-hit"
      :data-erase="erasable('mode')"
      @contextmenu="textMenu($event, 'mode')"
      :x="sheet.initialX - sheet.modeSize"
      :width="2 * sheet.modeSize"
      :y="sheet.modeY - sheet.modeSize * 0.85"
      :height="sheet.modeSize * 1.1"
    />
    </template>
    <g
      v-for="{ row, index: r } in tile.rows"
      :key="r"
      v-memo="rowMemo(row)"
      :data-box="translate('Sistema ') + (r + 1)"
      :transform="'translate(0 ' + row.y + ')'"
      @vue:mounted="keepRow($event, r)"
      @vue:unmounted="dropRow"
    >
      <line
        v-for="i in style.staff ? score.lines : 0"
        :key="i"
        :x1="row.left"
        :x2="row.right"
        :y1="(i - 1) * lineGap"
        :y2="(i - 1) * lineGap"
        :stroke="style.staffColor"
        :stroke-width="weight"
      />
      <g v-if="letters && !clean && style.staff" pointer-events="none" font-size="10" text-anchor="middle">
        <g v-for="i in 2 * score.lines - 1" :key="i" :transform="`translate(${Math.max(6,row.left - lineGap)} ${(2 * score.lines - i - 1) * lineGap / 2})`">
          <rect x="-5" y="-4" width="10" height="9" fill="var(--paper)" />
          <text y="3.5" fill="currentColor">{{ positions[i+2] }}</text>
        </g>
      </g>
      <g v-if="style.notes" v-for="(arc, ai) in row.arcs" :key="'arc' + ai" data-box="Arco">
        <path :d="bracketPath(arc)" fill="none" stroke="currentColor" :stroke-width="barWidth" />
        <path
          v-if="marking"
          class="erase-line"
          :data-erase="erasable('bracket', arc.note)"
          :d="bracketPath(arc)"
          fill="none"
          stroke="transparent"
          :stroke-width="lineGap * 0.7"
        />
        <text
          v-if="arc.kind === 'ocba'"
          class="greciliae"
          :font-size="fontSize"
          text-anchor="middle"
          :x="(arc.x + arc.end) / 2"
          :y="arc.y - lineGap * 0.65"
        >
          {{ specialMarks[1] }}
        </text>
      </g>
      <CommentMarker
        v-if="!clean && row.clefComments.length"
        :comments="row.clefComments"
        :editable="editable && row.clefGroup !== undefined"
        :data-erase="row.clefGroup === undefined ? undefined : erasable('comment', row.clefGroup)"
        @edit="emit('comment', row.clefGroup!)"
        :x="row.left + lineGap"
        :y="-2 * lineGap"
      />
      <Clef
        v-if="style.clef"
        data-box="Clave"
        :clef="row.clef"
        :transform="
          'translate(' +
          (row.left + clefWidth(row.clef.key) / 2) +
          ' ' +
          staffY(row.clef.line, score.lines) +
          ')'
        "
      />
      <rect
        v-if="style.clef && row.clefGroup !== undefined && !clean && !inspect"
        class="clef-hit"
        :data-erase="erasable('control', row.clefGroup, 0)"
        :x="row.left - lineGap / 4"
        :y="staffY(row.clef.line, score.lines) + Math.min(-lineGap, row.clef.flat ? clefFlatOffset(row.clef) - lineGap / 2 : 0)"
        :width="clefWidth(row.clef.key) + (row.clef.flat ? lineGap : 0) + lineGap / 2"
        :height="Math.max(lineGap, row.clef.flat ? clefFlatOffset(row.clef) + lineGap / 2 : 0) - Math.min(-lineGap, row.clef.flat ? clefFlatOffset(row.clef) - lineGap / 2 : 0)"
        fill="transparent"
        @contextmenu="context($event, row.clefGroup, undefined, 0)"
      >
        <title>{{ translate('Clave escrita · ↑ ↓ mudam a linha') }}</title>
      </rect>
      <line
        v-for="offset in style.notes && style.staff && row.custos !== undefined
          ? ledger(row.custos)
          : []"
        :key="'custos' + offset"
        :x1="row.right - lineGap"
        :x2="row.right"
        :y1="row.custos! + offset"
        :y2="row.custos! + offset"
        :stroke="style.staffColor"
        :stroke-width="weight"
      />
      <text
        v-if="row.custos !== undefined && style.notes"
        class="greciliae"
        data-box="Custos"
        :font-size="fontSize"
        text-anchor="end"
        :x="row.right"
        :y="row.custos + baseline"
      >
        {{ row.custos < bottom / 2 ? custos.down : custos.up }}
      </text>
      <text
        v-if="!clean && !inspect && row.forced"
        :x="row.right + lineGap / 2"
        :y="bottom / 2"
        :font-size="lineGap * 1.3"
        fill="#51709b"
        class="break-marker"
        :class="{ 'break-selected': selectedBar === row.forced }"
        :data-erase="symbolKey(row.forced)"
        :onPointerdown="viewing ? undefined : (e: PointerEvent) => pickBar(e, row.forced!)"
        @contextmenu="controlMenu($event, row.forced)"
      >
        ↵
        <title>{{ translate('Quebra de linha · clique para selecionar e Delete para desfazer') }}</title>
      </text>
      <g
        v-for="col in row.columns"
        :key="col.index"
        :class="{ projected: projection && gesture?.group === col.index }"
        :data-group="col.index"
        @contextmenu="context($event, col.index)"
        :data-box="translate('Grupo ') + col.index + ' · ' + (score.groups[col.index]?.lyric ?? '')"
        :transform="'translate(' + col.x + ' 0) scale(' + row.stretch + ' 1)'"
      >
        <g
          v-for="item in col.runs"
          :key="'n' + item.segment + '-' + item.layer"
          class="nabc"
          :visibility="ghost && ghost.operation.group===col.index && ghost.operation.segment===item.segment && ghost.operation.layer===item.layer && ghost.operation.split===null ? 'hidden' : undefined"
          :data-box="traditions[item.font] + ' · ' + item.source"
          :data-segment="item.segment"
          :data-layer="item.layer"
          :transform="'translate(' + item.x + ' ' + item.y + ')'"
          :fill="layerColor(style, item.font)"
          :font-size="item.size"
          :font-family="item.font"
          :onPointerdown="viewing ? undefined : (e: PointerEvent) => ancientDown(e, col.index, item)"
          @click="ancientClick($event, col.index, item)"
          @dblclick.stop="editable && ancientMenu($event, col.index, item)"
          @contextmenu="ancientMenu($event, col.index, item)"
        >
          <title>
            {{ traditions[item.font] }} · {{ item.source
            }}{{
              item.run.unsupported.length
                ? translate(' · Sem glifo para ') + item.run.unsupported.join(', ')
                : clean
                  ? ''
                  : translate(' · Clique duplo para editar ou arraste para posicionar')
            }}
          </title>
          <rect
            v-if="!clean"
            :x="item.run.left"
            :y="item.run.top"
            :width="item.run.right - item.run.left"
            :height="item.run.bottom - item.run.top"
            fill="transparent"
          />
          <template v-if="marking">
            <rect
              v-for="(box, unit) in item.run.bounds"
              :key="'unit' + unit"
              :x="box.left"
              :y="box.top"
              :width="box.right - box.left"
              :height="box.bottom - box.top"
              fill="transparent"
              :data-unit="unit"
              :data-erase="erasable('nabc', col.index, item.segment, item.layer, unit)"
            />
          </template>
          <text
            v-for="(sign, si) in item.run.signs"
            :key="si"
            :data-erase="erasable('nabc', col.index, item.segment, item.layer, sign.unit)"
            :data-unit="clean ? undefined : sign.unit"
            :transform="
              moving?.item === item && moving.unit === sign.unit ? moving.transform : undefined
            "
            :class="{
              moving: moving?.item === item && moving.unit === sign.unit,
              invalid: moving?.item === item && moving.unit === sign.unit && !moving.value,
            }"
            :x="sign.x"
            :y="sign.y"
            :font-family="sign.missing ? textFamily(style.textFont) : undefined"
          >
            {{ sign.char }}
          </text>
        </g>
        <CommentMarker
          v-if="!clean && col.comments.length"
          :comments="col.comments"
          :editable="editable"
          :data-erase="erasable('comment', col.index)"
          @edit="emit('comment', col.index)"
          :x="0"
          :y="
            Math.min(
              -2 * lineGap,
              ...col.glyphs.map((g) => g.y - 2 * lineGap),
              ...(col.above.length ? [col.aboveY - sheet.textSize - lineGap] : []),
            )
          "
        />
        <g
          v-for="(g, i) in projectedGlyphs && gesture?.group === col.index
            ? projectedGlyphs
            : col.glyphs"
          :key="i"
          :data-box="
            g.symbol.kind === 'note'
              ? translate('Nota ') + g.symbol.index + ' · ' + g.symbol.shape
              : g.symbol.kind
          "
          :visibility="style.notes || g.symbol.kind === 'clef' ? undefined : 'hidden'"
          :data-glyph="i"
          :data-erase="erasableSymbol(col.index, g.symbol)"
          @contextmenu="
            g.symbol.kind === 'note'
              ? context($event, col.index, g.symbol.index)
              : controlMenu($event, g.symbol)
          "
          :transform="'translate(' + g.x + ' ' + g.y + ')'"
        >
          <rect
            v-if="!clean && g.symbol.kind === 'division'"
            class="bar-hit"
            :class="{ 'bar-selected': selectedBar === g.symbol }"
            :x="-noteWidth * 0.4"
            :y="Math.min(0, -lineGap / 2)"
            :width="noteWidth * 0.8"
            :height="bottom + lineGap / 2"
            fill="transparent"
            :onPointerdown="viewing ? undefined : (e: PointerEvent) => pickBar(e, g.symbol)"
          />
          <rect
            v-if="!clean && g.symbol.kind === 'clef'"
            class="sign-hit"
            :x="-noteWidth"
            :width="2 * noteWidth"
            :height="bottom"
            fill="transparent"
          />
          <rect
            v-if="!clean && (g.symbol.kind === 'accidental' || g.symbol.kind === 'custos')"
            class="sign-hit"
            :x="-noteWidth / 2"
            :y="(g.custos ?? 0) - lineGap * 0.8"
            :width="noteWidth"
            :height="lineGap * 1.6"
            fill="transparent"
          />
          <g
            v-if="style.notes && g.custos !== undefined"
            data-box="Custos"
            :transform="
              'translate(' +
              (g.symbol.kind === 'clef' ? -(clefWidth(g.symbol.key) + lineGap) / 2 : 0) +
              ' ' +
              g.custos +
              ')'
            "
          >
            <line
              v-for="offset in style.staff ? ledger(g.custos) : []"
              :key="offset"
              :x1="-lineGap / 2"
              :x2="lineGap / 2"
              :y1="offset"
              :y2="offset"
              :stroke="style.staffColor"
              :stroke-width="weight"
            />
            <text class="greciliae" :font-size="fontSize" text-anchor="middle" :y="baseline">
              {{ g.custos < bottom / 2 ? custos.down : custos.up }}
            </text>
          </g>
          <g
            v-if="g.symbol.kind === 'note'"
            class="note"
            :class="{
              selected: selected === g.symbol.index,
              'source-match': matches?.has(g.symbol.index),
              'nabc-target': ghost && g.symbol.index>=ghost.first && g.symbol.index<ghost.end,
              ranged: included(g.symbol.index),
              pointed: target?.note.index === g.symbol.index,
            }"
            :data-note="g.symbol.index"
            :data-maestro-unit="lineGap" data-maestro-x="0" data-maestro-y="0"
            :data-erase="erasable('note', g.symbol.index)"
          >
            <title>{{ pitchNames[g.symbol.pitch ?? ''] }} · {{ g.symbol.shape }}</title>
            <line
              v-for="offset in style.staff ? ledger(g.y) : []"
              :key="offset"
              :x1="-lineGap / 2"
              :x2="lineGap / 2"
              :y1="offset"
              :y2="offset"
              :stroke="style.staffColor"
              :stroke-width="weight"
            />
            <line
              v-for="(custom, k) in style.staff
                ? fixedLedger(g.symbol, (74 * lineGap * 100) / style.scale / 210, bottom, g.y)
                : []"
              :key="'ledger' + k"
              :x1="custom.x1"
              :x2="custom.x2"
              :y1="custom.y"
              :y2="custom.y"
              :stroke="style.staffColor"
              :stroke-width="weight"
            />
            <text
              v-if="choralSign(g.symbol)"
              class="choral-sign"
              :data-erase="erasable('choral', g.symbol.index)"
              :font-size="sheet.textSize * 0.65"
              :y="Math.min(-lineGap * 0.85, -g.y - lineGap * 0.2)"
              text-anchor="middle"
              :fill="style.rubricColor"
              :font-family="textFamily(style.textFont)"
            >
              {{ choralSign(g.symbol) }}
            </text>
            <g
              v-if="nabcChoral(g.symbol)"
              :data-erase="erasable('nabcChoral', g.symbol.index)"
              :transform="
                'translate(0 ' +
                (Math.min(-lineGap * 0.85, -g.y - lineGap * 0.2) -
                  (choralSign(g.symbol) ? lineGap * 0.75 : 0) -
                  nabcChoral(g.symbol)!.bottom) +
                ')'
              "
              :font-size="lineGap * 0.65"
              fill="currentColor"
            >
              <text
                v-for="(item, k) in nabcChoral(g.symbol)!.signs"
                :key="'choral' + k"
                :x="item.x"
                :y="item.y"
                :font-family="item.missing ? textFamily(style.textFont) : 'gregall'"
              >
                {{ item.char }}
              </text>
            </g>
            <path
              v-if="g.join"
              :d="'M' + -noteWidth / 2 + ' 0v' + g.join"
              stroke="currentColor"
              :stroke-width="barWidth"
            />
            <Glyph
              v-if="g.compound === undefined"
              :shape="g.symbol.linea ? 'LineaPunctum' : g.symbol.shape"
              :position="g.symbol.position"
              :orientation="g.symbol.orientation ?? g.orientation"
              :tail="g.symbol.liquescence"
              :transform="g.symbol.glyph?.onset === 'InitioDebilis' ? 'scale(.7)' : undefined"
              :hollow="g.hollow"
            />
            <text
              v-else-if="g.compound"
              class="greciliae compound"
              v-bind="g.hollow ? hollowInk : {}"
              :font-size="fontSize"
              :x="-(g.inkOffset ?? 0)"
              :y="baseline + (g.inkRise ?? 0)"
            >
              {{ g.compound }}
            </text>
            <text
              v-if="g.symbol.special"
              class="greciliae"
              :font-size="fontSize"
              text-anchor="middle"
              :y="Math.min(-g.y - lineGap, -lineGap)"
              :data-box="translate('Sinal r') + g.symbol.special"
              :data-erase="erasable('special', g.symbol.index)"
            >
              {{ specialMarks[g.symbol.special] }}
            </text>
            <circle
              v-for="(dot, d) in g.dots"
              :key="'m' + d"
              :cx="noteWidth"
              :cy="dot"
              :r="lineGap / 9"
              fill="currentColor"
            />
            <line
              v-for="(stroke, h) in g.strokes"
              :key="'e' + h"
              :x1="stroke.start"
              :x2="stroke.end"
              :y1="stroke.y"
              :y2="stroke.y"
              stroke="currentColor"
              :stroke-width="lineGap / 12"
            />
            <line
              v-if="g.vertical"
              :y1="g.vertical"
              :y2="g.vertical + (Math.sign(g.vertical) * lineGap) / 3"
              stroke="currentColor"
              :stroke-width="lineGap / 10"
            />
            <MaestroInk v-for="(mark, mi) in maestroByNote.get(g.symbol.index) ?? []" :key="'maestro'+mi" :mark="mark" :unit="lineGap" />
            <rect
              v-if="!clean"
              class="hit"
              :x="-noteWidth / 2"
              :width="noteWidth"
              :y="g.stacked ? -lineGap / 4 : -lineGap / 2"
              :height="g.stacked ? lineGap / 2 : lineGap"
            />
            <!-- Os sinais são finos. O clique tem uma área maior sobre cada um. -->
            <template v-if="marking">
              <rect
                v-for="(stroke, h) in g.strokes"
                :key="'ee' + h"
                class="erase-hit"
                :data-erase="erasable('horizontal', g.symbol.index)"
                :x="stroke.start"
                :width="Math.max(lineGap / 2, stroke.end - stroke.start)"
                :y="stroke.y - lineGap * 0.3"
                :height="lineGap * 0.6"
              />
              <rect
                v-if="g.vertical"
                class="erase-hit"
                :data-erase="erasable('vertical', g.symbol.index)"
                :x="-lineGap * 0.35"
                :width="lineGap * 0.7"
                :y="g.vertical + (Math.sign(g.vertical) * lineGap) / 6 - lineGap * 0.3"
                :height="lineGap * 0.6"
              />
              <circle
                v-for="(dot, d) in g.dots"
                :key="'em' + d"
                class="erase-hit"
                :data-erase="erasable('mora', g.symbol.index)"
                :cx="noteWidth"
                :cy="dot"
                :r="lineGap * 0.35"
              />
            </template>
          </g>
          <text
            v-else-if="g.symbol.kind === 'division' && g.symbol.sign === '`'"
            class="greciliae"
            :font-size="fontSize"
            :y="baseline + 1.5 * lineGap"
            text-anchor="middle"
          >
            {{ '\ue065' }}
          </text>
          <path
            v-else-if="g.symbol.kind === 'division'"
            :d="division(g.symbol.sign)"
            stroke="currentColor"
            :stroke-width="barWidth"
          />
          <Clef
            v-else-if="g.symbol.kind === 'clef' && style.clef"
            :clef="g.symbol"
            :transform="'translate(0 ' + staffY(g.symbol.line, score.lines) + ')'"
          />
          <text
            v-else-if="g.symbol.kind === 'accidental'"
            class="greciliae"
            :font-size="fontSize"
            text-anchor="middle"
            :y="baseline"
          >
            {{ accidentals[g.symbol.sign[0].toLowerCase()] }}
          </text>
        </g>
        <text
          v-for="(item, a) in col.above"
          :key="'above' + a"
          class="above-annotation"
          :x="item.x"
          :y="col.aboveY"
          :font-size="item.size"
          :font-family="textFamily(item.chord ? 'TeX Gyre Pagella' : style.aboveFont, !!printLayout)"
          :font-style="item.chord ? 'normal' : 'italic'"
          :fill="item.color ?? style.aboveColor"
          :data-erase="
            item.note === undefined
              ? erasable(item.chord ? 'chord' : 'above', col.index)
              : erasable(item.chord ? 'chordNote' : 'aboveNote', item.note)
          "
        >
          {{ item.text }}
          <title v-if="editable">{{ translate(item.chord ? 'Clique duplo para editar a cifra' : 'Clique duplo para editar o texto acima da pauta') }}</title>
        </text>
        <text
          v-if="col.translation"
          class="translation"
          text-anchor="middle"
          :x="col.translationX"
          :y="col.translationY"
          :font-size="col.translationSize"
          font-style="italic"
          :fill="col.translationColor ?? style.textColor"
          :data-erase="erasable('translation', col.index)"
        >
          <tspan font-style="italic">{{ col.translation }}</tspan>
          <title v-if="editable">{{ translate('Clique duplo para editar a tradução') }}</title>
        </text>
        <g
          :transform="'translate(0 ' + row.lyricY + ')'"
          :font-size="sheet.textSize"
          :fill="style.textColor"
        >
          <g
            v-if="col.tied"
            class="syllable"
            :class="{ target: preview?.slot.group === col.index || ghost?.operation.group===col.index }"
            :data-box="translate('Sílaba · ') + col.lyric"
            :data-erase="erasable('lyric', col.index)"
          >
            <template v-for="(piece, index) in col.tied" :key="index">
              <template v-if="piece.run.tie">
                <path v-for="d in piece.paths" :key="d" :d="d" fill="none"
                  :stroke="piece.run.color ? rubricInk() : col.color ?? style.textColor"
                  :stroke-width="piece.strokeWidth" />
              </template>
              <text v-else-if="piece.run.text" :x="piece.x" :font-size="col.size" :fill="col.color">
                <tspan v-for="(part, i) in symbolRuns([piece.run])" :key="i"
                  v-bind="lyricAttrs(part, col.size)">{{ part.text }}</tspan>
              </text>
            </template>
          </g>
          <text
            v-else-if="col.lyric"
            class="syllable"
            :class="{ target: preview?.slot.group === col.index || ghost?.operation.group===col.index }"
            :x="-col.textLeft"
            :font-size="col.size === sheet.textSize ? undefined : col.size"
            :fill="col.color"
            :data-box="translate('Sílaba · ') + col.lyric"
            :data-erase="erasable('lyric', col.index)"
          >
            <template v-if="col.formatted">
              <tspan
                v-for="(part, index) in symbolRuns(col.formatted)"
                :key="index"
                v-bind="lyricAttrs(part, col.size)"
              >
                {{ part.text }}
              </tspan>
            </template>
            <template v-else>
              <tspan v-if="col.rubric" :fill="style.rubricColor">{{ col.rubric }}</tspan>
              <template
                v-for="(part, index) in splitSymbols(col.lyric.slice(col.rubric.length))"
                :key="index"
                ><tspan v-if="part.symbol" :fill="style.symbolColor">{{ part.text }}</tspan
                ><template v-else>{{ part.text }}</template></template
              >
            </template>
          </text>
          <text v-if="col.hyphen !== undefined" :x="col.hyphen" text-anchor="middle">-</text>
        </g>
      </g>
    </g>
    <template v-if="!tile.tiled">
    <g
      v-if="spot && writing"
      class="above-ghost"
      aria-hidden="true"
      :transform="'translate(' + spot.x + ' ' + spot.y + ')'"
    >
      <rect
        :y="-sheet.textSize"
        :width="sheet.textSize * 5"
        :height="sheet.textSize * 1.35"
        :rx="sheet.textSize / 6"
      />
      <text
        :x="sheet.textSize * 0.3"
        :font-size="sheet.textSize * 0.85"
        :font-family="textFamily(style.aboveFont, false)"
        font-style="italic"
      >
        {{ translate('Escrever') }}
      </text>
    </g>
    <g v-if="ghost && insertingNabc" class="nabc-ghost" aria-hidden="true"
      :transform="'translate('+ghost.x+' '+ghost.y+') scale('+ghost.stretch+' 1)'"
      :font-size="ghost.size" :font-family="insertingNabc.font">
      <rect :x="ghost.run.left-12" :y="ghost.run.top-10" :width="ghost.run.right-ghost.run.left+24" :height="ghost.run.bottom-ghost.run.top+20" rx="12" fill="#d4f6eb" stroke="#007c72" stroke-width="4"/>
      <text v-for="(sign,i) in ghost.run.signs" :key="i" :x="sign.x" :y="sign.y"
        :font-family="sign.missing ? 'serif':undefined"
        :fill="sign.unit===ghost.run.units.length-1?'#006b61':layerColor(style,insertingNabc.font)">{{sign.char}}</text>
    </g>
    <g v-if="boxes.length || area" class="selection" aria-hidden="true">
      <rect
        v-for="(box, i) in boxes"
        :key="i"
        class="chosen"
        :x="box.left - lineGap / 8"
        :y="box.top - lineGap / 8"
        :width="box.right - box.left + lineGap / 4"
        :height="box.bottom - box.top + lineGap / 4"
      />
      <rect
        v-if="area"
        class="marquee"
        :x="area.left"
        :y="area.top"
        :width="area.right - area.left"
        :height="area.bottom - area.top"
      />
    </g>
    <g
      v-if="preview"
      class="preview"
      :transform="'translate(' + preview.x + ' ' + preview.y + ')'"
      aria-hidden="true"
    >
      <line
        v-for="offset in style.staff && preview.slot.shape in simpleShapes
          ? ledger(preview.offset)
          : []"
        :key="offset"
        :x1="-lineGap / 2"
        :x2="lineGap / 2"
        :y1="offset"
        :y2="offset"
        stroke="currentColor"
        :stroke-width="weight"
      />
      <Glyph
        v-if="preview.slot.shape in simpleShapes"
        :shape="simpleShapes[preview.slot.shape as keyof typeof simpleShapes]"
        :position="preview.slot.position"
      />
      <text
        v-else-if="preview.slot.shape in pitchedSigns"
        class="greciliae"
        :font-size="fontSize"
        text-anchor="middle"
        :y="baseline"
      >
        {{
          preview.slot.shape === 'manualCustos'
            ? preview.offset < bottom / 2
              ? custos.down
              : custos.up
            : accidentals[pitchedSigns[preview.slot.shape as keyof typeof pitchedSigns]]
        }}
      </text>
      <text
        v-else-if="preview.slot.shape === 'virgula'"
        class="greciliae"
        :font-size="fontSize"
        :y="baseline + 1.5 * lineGap"
        text-anchor="middle"
      >
        {{ '\ue065' }}
      </text>
      <Clef
        v-else-if="
          preview.slot.shape === 'c' || preview.slot.shape === 'f' || preview.slot.shape === 'cb' || preview.slot.shape === 'fb'
        "
        :clef="{
          kind: 'clef',
          key: preview.slot.shape.startsWith('f') ? 'f' : 'c',
          line: preview.slot.line!,
          flat: preview.slot.shape.endsWith('b'),
        }"
      />
      <g v-else-if="preview.slot.shape === 'break' || preview.slot.shape === 'ragged'">
        <path
          :d="'M0 ' + -lineGap + 'V' + (bottom + lineGap)"
          stroke="currentColor"
          :stroke-width="barWidth * 1.7"
          stroke-dasharray="32 22"
        />
        <text :y="-lineGap / 3" :font-size="lineGap * 1.5">↵</text>
      </g>
      <path
        v-else
        :d="division(signs[preview.slot.shape as keyof typeof signs])"
        stroke="currentColor"
        :stroke-width="barWidth * 1.6"
      />
    </g>
    <text
      v-if="!sheet.systems.length"
      :x="sheet.width / 2"
      :y="sheet.margin + 5 * lineGap"
      text-anchor="middle"
      :font-size="sheet.textSize"
    >
      {{ translate('Esta peça não contém uma melodia.') }}
    </text>
    </template>
  </svg>
  </template>
  <Inspector v-if="inspect && svg" :svg="svg" :sheet="sheet" :score="score" />
</template>

<style scoped>
.above-ghost {
  pointer-events: none;
}
.above-ghost rect {
  fill: #d4f6eb;
  stroke: #007c72;
  stroke-width: 6;
  stroke-dasharray: 28 18;
}
.above-ghost text {
  fill: #006b61;
}
.erasing,
.erasing * {
  cursor: crosshair !important;
}
/* Mostra o que será apagado. */
.erase-hit {
  fill: transparent;
}
.greciliae[data-erase] {
  pointer-events: auto;
}
.erase-line {
  pointer-events: stroke;
}
.erase-hit,
.erase-line,
.bar-hit {
  cursor: pointer;
}
.selection {
  pointer-events: none;
}
.chosen,
.marquee {
  fill: color-mix(in srgb, var(--sheet-select) 12%, transparent);
  stroke: var(--sheet-select);
  stroke-width: 1.5px;
  vector-effect: non-scaling-stroke;
}
.marquee {
  stroke-width: 1px;
  stroke-dasharray: 5 3;
}
.erasing .erase-line:hover {
  stroke: color-mix(in srgb, var(--sheet-invalid) 35%, transparent);
}
.erasing .note:hover .hit,
.erasing .erase-hit:hover,
.erasing .bar-hit:hover,
.erasing .clef-hit:hover {
  fill: color-mix(in srgb, var(--sheet-invalid) 35%, transparent);
}
.erasing .note:has(.erase-hit:hover) .hit {
  fill: transparent;
}
.erasing text[data-erase]:hover,
.erasing text[data-erase]:hover tspan,
.erasing g[data-erase]:not(.note):hover {
  fill: var(--sheet-invalid);
  color: var(--sheet-invalid);
}
.bar-selected {
  fill: color-mix(in srgb, var(--sheet-select) 20%, transparent);
  stroke: var(--sheet-select);
  stroke-width: 8;
}
.inspecting,
.viewing * {
  pointer-events: none;
}
.sheet {
  display: block;
  background: white;
  box-shadow: var(--elev-2);
  margin: auto;
  user-select: none;
}
.booklet-block,.booklet-gap{cursor:pointer}
.booklet-hit{fill:transparent;stroke:transparent}
.booklet-gap rect{fill:var(--sheet-insert);fill-opacity:.07;stroke:var(--sheet-insert);stroke-dasharray:8 6;stroke-width:2}
.booklet-gap text{fill:var(--sheet-insert);pointer-events:none}
.booklet-block:hover .booklet-hit,.booklet-gap:hover rect,.booklet-hit.booklet-selected,.booklet-gap rect.booklet-selected{stroke:var(--sheet-insert);stroke-width:3}
.note,
.syllable {
  cursor: pointer;
}
/* Cursor fixo na nota: mudar o da folha inteira ao aproximar o mouse obrigava a
   WebKitGTK a recalcular tudo (cerca de 100 ms por vez). */
.note {
  cursor: ns-resize;
}
.erasing .note {
  cursor: pointer;
}
.nabc {
  cursor: pointer;
}
.nabc text[data-unit] {
  cursor: grab;
  touch-action: none;
}
.nabc text.moving {
  cursor: grabbing;
  fill: var(--sheet-insert);
}
.nabc text.moving.invalid {
  fill: var(--sheet-invalid);
}
.nabc text:hover {
  fill: var(--sheet-hover);
}
.syllable:hover {
  fill: var(--sheet-hover);
  text-decoration: underline;
}
.hit {
  fill: transparent;
}
.inserting {
  cursor: crosshair;
}
.inserting-nabc .nabc,
.nabc-ghost,
.inserting .note,
.inserting .syllable,
.preview {
  pointer-events: none;
}
.preview {
  color: var(--sheet-insert);
  opacity: 0.85;
}
.preview :deep(.greciliae:not(.hollow)) {
  stroke: white;
  stroke-width: 0.04em;
  paint-order: stroke;
}
.syllable.target {
  fill: var(--sheet-insert);
  text-decoration: underline;
}
.invalid {
  cursor: not-allowed;
}
.note {
  touch-action: none;
}
.source-match .hit {
  fill: #e7ae3359;
  stroke: #bc8414;
  vector-effect: non-scaling-stroke;
}
.pointed .hit,
.selected .hit {
  fill: color-mix(in srgb, var(--sheet-select) 25%, transparent);
  stroke: var(--sheet-select);
  vector-effect: non-scaling-stroke;
}
.pointed .hit {
  fill: color-mix(in srgb, var(--sheet-hover) 25%, transparent);
  stroke: var(--sheet-hover);
  stroke-width: 2px;
}
.projected .note {
  color: var(--sheet-insert);
}
.note.nabc-target .hit,
.dragging .pointed .hit {
  fill: color-mix(in srgb, var(--sheet-insert) 20%, transparent);
  stroke: var(--sheet-insert);
}
.invalid .pointed .hit {
  fill: color-mix(in srgb, var(--sheet-invalid) 20%, transparent);
  stroke: var(--sheet-invalid);
}
.ranged .hit {
  fill: color-mix(in srgb, var(--sheet-select) 20%, transparent);
  stroke: var(--sheet-select);
  stroke-width: 1.5;
  vector-effect: non-scaling-stroke;
}
.ranged .hit:not(:hover) {
  stroke-dasharray: 3 1;
}
.clef-hit {
  cursor: pointer;
}
.break-marker,
.heading,
.title-hint,
.translation,
.above-annotation {
  cursor: pointer;
}
.break-marker:hover,
.break-selected,
.heading:hover,
.title-hint:hover,
.translation:hover,
.above-annotation:hover {
  fill: var(--sheet-hover);
}
.break-selected {
  font-weight: bold;
  text-decoration: underline;
}
.title-hint {
  fill: #8a8178;
}
.inserting .heading,
.inserting .title-hint,
.inserting .translation,
.inserting .above-annotation {
  pointer-events: none;
}
</style>
