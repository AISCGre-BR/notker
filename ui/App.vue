<script setup lang="ts">
import { computed, nextTick, onMounted, ref, shallowRef, watch } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
  ArrowDown,
  ArrowUp,
  CircleAlert,
  ClipboardPaste,
  CodeXml,
  Columns2,
  Eraser,
  Maximize2,
  FileMusic,
  FolderOpen,
  Minus,
  MousePointer2,
  Music2,
  PanelLeft,
  Pause,
  Play,
  Plus,
  Redo2,
  Save,
  Scan,
  ScanSearch,
  SlidersHorizontal,
  SkipBack,
  Trash2,
  Undo2,
  X,
  Type,
  SquarePlus,
  Check,
  Search,
} from '@lucide/vue'
import GabcEditor from './GabcEditor.vue'
import MetadataEditor from './MetadataEditor.vue'
import AnnotationEditor from './AnnotationEditor.vue'
import ShortcutEditor from './ShortcutEditor.vue'
import { readShortcuts, shortcutChord, type ShortcutAction, type Shortcuts } from './shortcuts'
import InlineLyric from './InlineLyric.vue'
import ScoreMenu from './ScoreMenu.vue'
import PrintPreview from './PrintPreview.vue'
import Sheet from './Sheet.vue'
import { pitchedSigns, shapeLabels } from './summary'
import { readEngraving } from './engraving'
import { nabcIssues, type NabcTool } from './nabc'
import NabcTools from './NabcTools.vue'
import type { NabcInsertion } from './nabcInsertion'
import Palette from './Palette.vue'
import LyricsMenu from './LyricsMenu.vue'
import { lyricFields } from './lyrics'
import EngravingPanel from './EngravingPanel.vue'
import {
  pitchNames,
  positions,
  type SimpleShape,
  plainText,
  simpleShapes,
  type Action,
  type Tool,
  tools,
  signs,
  type ContextTarget,
  type Operation,
  type Range,
  type Passage,
  type Insertion,
  type Note,
  type MusicSymbol,
} from './model'
import { paperWidth } from './layout'
import { useDocument } from './useDocument'
import { usePlayback } from './usePlayback'
import { useSession } from './useSession'
import SyllableWindow from './SyllableWindow.vue'
import ReferencePanel from './ReferencePanel.vue'
import GregoBaseSearch from './GregoBaseSearch.vue'
import HelpDialog from './HelpDialog.vue'
import MenuBar from './MenuBar.vue'
import CommandPalette from './CommandPalette.vue'
import type { Menu } from './actions'

const view = ref(0)
const codeVisible = computed(() => view.value === 1 || view.value === 2)
const {
  code,
  recovery,
  recoveryWarning,
  restoreRecovery,
  acceptRecoveryDraft,
  discardRecovery,
  name,
  format,
  dirty,
  notice,
  pages,
  piece,
  score,
  selected,
  anchor,
  range,
  change,
  passage,
  copied,
  inlineCopy,
  notes,
  note,
  busy,
  editable,
  canUndo,
  canRedo,
  confirmDiscard,
  load,
  openGregobase,
  startBlank,
  startWithLyrics,
  saveAs,
  exportScore,
  exportLatex,
  previewStep,
  edit,
  insert,
  setLyrics,
  setMetadata,
  select,
  undo,
  notify,
} = useDocument(codeVisible)
const { pending, applying } = code
const sourceEditor = ref<InstanceType<typeof GabcEditor>>()
const { playing, tempo, toggle, stop, audition } = usePlayback(notes, selected)
const recording = useSession(score, notice)
const views = [
  { label: 'Partitura', icon: FileMusic },
  { label: 'Dividido', icon: Columns2 },
  { label: 'Código', icon: CodeXml },
  { label: 'Inspecionar', icon: ScanSearch },
]
const inspecting = computed(() => view.value === 3)
const sidebar = ref(true)
const engraving = ref(readEngraving())
const panel = ref<'notes' | 'nabc' | 'style'>('notes')
const nabcTool = ref<NabcTool>()
watch(
  engraving,
  (value) => {
    try {
      localStorage.setItem('notker.engraving', JSON.stringify(value))
    } catch {
      notify('Os ajustes de aparência serão mantidos só nesta sessão.')
    }
  },
  { deep: true },
)
const tool = ref<Tool>()
const erasing = ref(false)
const reference = ref(false)
const lockedGroup = ref<number>()
const gregobase = ref(false)
const help = ref(false)
const keyboardEntry = ref(false)
const keyboardShape = ref<SimpleShape>('punctum')
let keyQueue = Promise.resolve()
let keyGeneration = 0
function toggleKeyboard() {
  chooseTool()
  keyboardEntry.value = !keyboardEntry.value
  keyGeneration++
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur()
}
function keyboardNote(position: string) {
  const generation = keyGeneration
  const shape = keyboardShape.value
  keyQueue = keyQueue.then(async () => {
    if (generation !== keyGeneration || !keyboardEntry.value || !editable.value || !score.value)
      return
    const empty = score.value.groups.findIndex((g) => !g.symbols.length)
    const group =
      currentGroup.value >= 0 ? currentGroup.value : empty >= 0 ? empty : score.value.groups.length
    stop()
    await audition(insert({
      group,
      anchor: note.value ? selected.value : null,
      after: true,
      position,
      shape,
    })).catch(() => notify('Não foi possível reproduzir a nota.'))
  })
}
watch([piece, view, pending], () => {
  keyboardEntry.value = false
  keyGeneration++
})
const hover = ref<Insertion>()
const noteHint = ref('')
const destination = computed(() => {
  const slot = hover.value
  if (!slot) return ''
  const lyric = plainText(score.value.groups[slot.group]?.lyric ?? '')
  const detail =
    (slot.line ? 'Linha ' + slot.line + ' · ' : '') +
    (slot.edge === undefined ? '' : slot.edge ? 'Extremidade · ' : 'Interior · ')
  const target = detail + (lyric ? '“' + lyric + '”' : 'Grupo ' + (slot.group + 1))
  if (slot.anchor === null) return target
  return target + (slot.after ? ' · depois da nota ' : ' · antes da nota ') + (slot.anchor + 1)
})
// Salvar mantém o formato atual; o menu Arquivo permite escolher o outro.
async function save(target = format.value) {
  if (pending.value) await code.apply()
  await saveAs(target)
}
function chooseNabc(chosen?: NabcTool) {
  chooseTool()
  if (chosen) {
    keyboardEntry.value = false
    keyGeneration++
    nabcTool.value = chosen
  }
}
async function insertNabc(op: NabcInsertion, index?: number) {
  if (!editable.value || !nabcTool.value) return
  stop()
  if (await change(op) && index !== undefined) select(index)
}
watch([panel,sidebar], () => {
  if (panel.value === 'nabc' || nabcTool.value) chooseTool()
})
function chooseTool(shape?: Tool) {
  nabcTool.value = undefined
  erasing.value = false
  if (shape) {
    keyboardEntry.value = false
    keyGeneration++
  }
  stop()
  anchor.value = undefined
  tool.value = shape
}
watch(pending, (draft) => {
  if (draft) chooseTool()
})
watch([view, piece, name, () => engraving.value.notes], () => {
  nabcTool.value = undefined
  hover.value = undefined
  tool.value = undefined
})
const searching = ref(false)
const printing = ref(false)
const metadata = ref(false)
const annotationGroup = ref<number>()
const shortcutDialog = ref(false)
const shortcuts = ref(readShortcuts())
const modal = computed(
  () =>
    metadata.value ||
    lockedGroup.value !== undefined ||
    gregobase.value ||
    help.value ||
    annotationGroup.value !== undefined ||
    shortcutDialog.value ||
    searching.value ||
    !!recovery.value,
)
function saveShortcuts(value: Shortcuts) {
  shortcuts.value = value
  try {
    localStorage.setItem('notker.shortcuts', JSON.stringify(value))
  } catch {
    notify('Os atalhos serão mantidos só nesta sessão.')
  }
  shortcutDialog.value = false
}
async function recover() {
  const copy = await restoreRecovery()
  if (!copy) return
  if (copy.draft !== null) {
    view.value = 1
    await nextTick()
    if (code.ready.value) {
      code.input(copy.draft)
      acceptRecoveryDraft()
    } else {
      const off = watch(code.ready, (ready) => {
        if (ready) {
          off()
          code.input(copy.draft!)
          acceptRecoveryDraft()
        }
      })
    }
  }
  notify('Cópia recuperada. Salve para confirmar as alterações.')
}
function editAnnotations(group: number) {
  if (!editable.value || !score.value?.groups[group]) return
  closeMenu()
  annotationGroup.value = group
}
async function saveAnnotations(lyric: string) {
  const group = annotationGroup.value
  if (group === undefined) return
  if (await setLyrics([{ group, lyric, joined: score.value.groups[group].joined }]))
    annotationGroup.value = undefined
}
async function saveMetadata(changes: { name: string; value: string }[]) {
  if (await setMetadata(changes)) metadata.value = false
}
async function openPrint() {
  if (pending.value) await code.apply()
  if (!editable.value || !score.value) return
  stop()
  printing.value = true
}
const workspace = ref<HTMLElement>()
const zoom = ref(100)
const lyricMenu = ref<InstanceType<typeof LyricsMenu>>()
const lyricStart = ref<number>()
const fields = computed(() => lyricFields(score.value?.groups ?? []))
const currentGroup = computed(
  () =>
    score.value?.groups.findIndex((group) =>
      group.symbols.some((s) => s.kind === 'note' && s.index === selected.value),
    ) ?? -1,
)

const sheet = ref<InstanceType<typeof Sheet>>()
const context = ref<ContextTarget>()
const paletteDrag = ref<Action>()
const highlight = ref<Range>()
const inlineTarget = ref<number>()
const inline = ref<{ group: number; x: number; y: number }>()
const pasteTitle = computed(() => {
  const last = range.value?.last ?? selected.value
  const group = score.value?.groups.find((g) =>
    g.symbols.some((s) => s.kind === 'note' && s.index === last),
  )
  if (!group) return 'Colar na peça vazia (Ctrl+V)'
  const where = inlineCopy.value
    ? 'da nota ' + (last + 1)
    : 'do grupo ' +
      (score.value.groups.indexOf(group) + 1) +
      (group.lyric ? ' “' + plainText(group.lyric) + '”' : '')
  return 'Colar ' + copied.value + ' nota(s) depois ' + where + ' (Ctrl+V)'
})
const removing = ref<'cut' | 'delete'>()
const affected = computed(() => {
  const { first, last } = range.value ?? { first: selected.value, last: selected.value }
  return (
    score.value?.groups.filter((g) =>
      g.symbols.some((s) => s.kind === 'note' && s.index >= first && s.index <= last),
    ) ?? []
  )
})
const count = computed(() => (range.value ? range.value.last - range.value.first + 1 : 1))
function closeMenu() {
  context.value = undefined
  highlight.value = undefined
}
function openMenu(t: ContextTarget) {
  stop()
  notice.value = ''
  closeMenu()
  context.value = t
}
const issues = computed(() => (score.value ? nabcIssues(score.value, engraving.value) : []))
const issueIndex = ref(0)
watch(issues, () => (issueIndex.value = 0))
function reviewNabc() {
  const problem = issues.value[issueIndex.value]
  if (!problem || !editable.value) return
  issueIndex.value = (issueIndex.value + 1) % issues.value.length
  const { group, index, segment, layer } = problem
  if (view.value > 1) view.value = 1
  chooseTool()
  if (index !== undefined) move(index)
  openMenu({ group, index, nabc: { segment, layer }, x: window.innerWidth - 12, y: 80 })
}
async function operate(op: Operation) {
  stop()
  if (await change(op)) {
    if ('index' in op) select(op.index)
    else if (context.value?.index !== undefined) select(context.value.index)
    closeMenu()
  }
}
// Barra selecionada na pauta. Outro clique, tecla de navegação ou edição a solta.
const selectedBar = shallowRef<{ group: number; ordinal: number; symbol: MusicSymbol }>()
watch([score, selected, view], () => (selectedBar.value = undefined))
function leaveForSheet() {
  sourceEditor.value?.leaveCode()
  selectedBar.value = undefined
}
function selectBar(bar: NonNullable<typeof selectedBar.value>) {
  closeMenu()
  stop()
  anchor.value = undefined
  selectedBar.value = bar
  if (erasing.value) apply('remove')
}
watch(startBlank, (value) => value && (gregobase.value = true))
async function chooseChant(id: number) {
  stop()
  if (await openGregobase(id)) gregobase.value = false
}
const starter = ref('')
const blank = computed(
  () =>
    !dirty.value &&
    name.value === 'Sem título.gabc' &&
    notes.value.length === 1 &&
    fields.value.length === 1 &&
    fields.value[0].lyric === 'A',
)
async function createSyllables() {
  if (starter.value.trim() && (await startWithLyrics(starter.value))) starter.value = ''
}
// Diz o que dá para fazer com o que está selecionado agora.
const guidance = computed(() => {
  if (erasing.value) return 'Borracha: clique em uma nota ou barra para apagar · Esc sai'
  if (tool.value) return 'Clique na pauta para inserir ' + tools[tool.value] + ' · Esc termina'
  if (selectedBar.value) return 'Barra selecionada · Delete apaga'
  if (range.value) return 'Trecho selecionado · Ctrl+C copia · ↑ ↓ transpõe · Delete apaga'
  if (!note.value) return 'Escolha uma forma na paleta e clique na pauta'
  return 'Arraste a nota ou use ↑ ↓ para mudar a altura · Delete apaga · clique na sílaba para escrever'
})
function toggleEraser() {
  const next = !erasing.value
  chooseTool()
  keyboardEntry.value = false
  keyGeneration++
  erasing.value = next
}
function erase(index: number) {
  if (!editable.value) return
  move(index)
  apply('remove')
}
function lockSyllable() {
  if (!editable.value || currentGroup.value < 0) return
  chooseTool()
  closeMenu()
  lockedGroup.value = currentGroup.value
}
function playRange(first: number, last: number) {
  toggle({ first, last }).catch(() => notify('Não foi possível iniciar a reprodução de áudio.'))
}
watch(score, () => {
  const group = lockedGroup.value
  if (group !== undefined && !score.value?.groups[group]) lockedGroup.value = undefined
})
watch([piece, name], () => (lockedGroup.value = undefined))
function onNote(index: number, action: Action) {
  closeMenu()
  move(index)
  apply(action)
}
function navigateCode({ first, last }: Range) {
  if (!editable.value || last >= notes.value.length) return
  if (first === last) {
    chooseTool()
    move(first)
  } else span(first, last)
}
function span(first: number, last: number) {
  closeMenu()
  chooseTool()
  select(first)
  select(last, true)
}
function dragFromPalette(action: Action) {
  paletteDrag.value = action
  chooseTool(action in tools ? (action as Tool) : undefined)
}
function finishDrop() {
  paletteDrag.value = undefined
  chooseTool()
}
function closeInline() {
  inlineTarget.value = undefined
  inline.value = undefined
  highlight.value = undefined
}
async function editInline(group: number) {
  closeMenu()
  chooseTool()
  const target = score.value.groups[group]
  if (!target) return
  const ns = target.symbols.filter((s) => s.kind === 'note')
  if (ns.length) {
    select(ns[0].index)
    highlight.value = { first: ns[0].index, last: ns.at(-1)!.index }
  }
  inlineTarget.value = group
  await nextTick()
  await nextTick()
  const point = sheet.value?.lyricPoint(group)
  if (!point) {
    closeInline()
    editLyric(group)
    return
  }
  inline.value = { group, x: point.x, y: point.y }
}
async function navigateInline(direction: number, text: string) {
  const i = fields.value.findIndex((f) => f.group === inline.value?.group)
  const target = fields.value[i + direction]
  if (target && i >= 0) {
    if (fields.value[i].lyric !== text) {
      await saveInline(text)
      if (inline.value) return
    }
    await editInline(target.group)
  }
}
async function saveInline(text: string, joined?: boolean) {
  if (!inline.value) return
  const { group } = inline.value
  const current = score.value.groups[group]
  const changes = [{ group, lyric: text, joined: current.joined, append: false }]
  const next = fields.value.find((f) => f.group > group && f.musical)
  if (joined !== undefined)
    changes.push({
      group: next?.group ?? group + 1,
      lyric: next?.lyric ?? '',
      joined,
      append: !next,
    })
  if (await setLyrics(changes)) {
    closeInline()
    if (joined !== undefined) await editInline(next?.group ?? group + 1)
  }
}
function selectionAction(type: Passage, delta = 0) {
  stop()
  if (type === 'delete' || type === 'cut') {
    removing.value = type
    return
  }
  void passage(type, delta)
}
const cancelRemove = ref<HTMLButtonElement>()
const approveRemove = ref<HTMLButtonElement>()
watch(removing, async (value) => {
  if (value) {
    await nextTick()
    cancelRemove.value?.focus()
  }
})
function cycleConfirm() {
  if (document.activeElement === cancelRemove.value) approveRemove.value?.focus()
  else cancelRemove.value?.focus()
}
function confirmRemove() {
  if (!removing.value) return
  void passage(removing.value)
  removing.value = undefined
}
watch([view, piece], () => {
  closeMenu()
  closeInline()
  removing.value = undefined
  if (inspecting.value) anchor.value = undefined
})
function editLyric(group: number) {
  if (!editable.value || !fields.value.length) return
  chooseTool()
  lyricStart.value = Math.max(
    0,
    fields.value.findIndex((field) => field.group === group),
  )
}

function closeLyrics(index?: number) {
  lyricStart.value = undefined
  if (index !== undefined) move(index)
}

function updateTempo(event: Event) {
  const input = event.target as HTMLInputElement
  tempo.value = Math.max(30, Math.min(240, Number(input.value) || 90))
  input.value = String(tempo.value)
}

function magnify(value: number) {
  zoom.value = Math.max(30, Math.min(250, Math.round(value)))
}
async function wheelZoom(event: WheelEvent) {
  const el = workspace.value
  const page = el?.querySelector('.sheet')
  if (!el || !page) return
  const box = page.getBoundingClientRect()
  const rx = (event.clientX - box.left) / box.width,
    ry = (event.clientY - box.top) / box.height
  magnify(zoom.value - Math.sign(event.deltaY) * 10)
  await nextTick()
  const next = page.getBoundingClientRect()
  el.scrollBy(
    next.left + rx * next.width - event.clientX,
    next.top + ry * next.height - event.clientY,
  )
}
function pan(event: PointerEvent) {
  if (event.button !== 1 || !workspace.value) return
  event.preventDefault()
  const el = workspace.value
  const x = el.scrollLeft + event.clientX,
    y = el.scrollTop + event.clientY
  const move = (p: PointerEvent) => el.scrollTo(x - p.clientX, y - p.clientY)
  function end() {
    el.style.cursor = ''
    el.removeEventListener('pointermove', move)
    el.removeEventListener('lostpointercapture', end)
  }
  el.style.cursor = 'grabbing'
  el.setPointerCapture(event.pointerId)
  el.addEventListener('pointermove', move)
  el.addEventListener('lostpointercapture', end)
}
function fit() {
  if (workspace.value) magnify(Math.floor(((workspace.value.clientWidth - 64) / paperWidth) * 100))
}
function move(index: number, extend = false) {
  stop()
  selectedBar.value = undefined
  select(index, extend)
}
function shiftNote(index: number, delta: number) {
  if (!editable.value) return
  move(index)
  const result = edit('step', delta)
  if (result) hear(result)
}
function apply(action: Action, value?: number) {
  stop()
  const bar = selectedBar.value
  selectedBar.value = undefined
  if (bar && action === 'remove') {
    if (editable.value)
      void operate({ type: 'removeSign', group: bar.group, ordinal: bar.ordinal })
    return
  }
  if (range.value && action === 'step') return selectionAction('transpose', value)
  if (
    action === 'remove' &&
    (range.value || affected.value.some((g) => g.nabc || g.comments.length))
  )
    return selectionAction('delete')
  const result = edit(action, value)
  if ((action === 'insert' || action === 'step') && result) hear(result)
}
function place(slot: Insertion) {
  if (!editable.value) return
  stop()
  const { shape, group, anchor, after } = slot
  if (shape in simpleShapes) hear(insert(slot))
  else {
    const sign =
      shape === 'c' || shape === 'f' || shape === 'cb'
        ? shape + slot.line
        : shape in pitchedSigns
          ? slot.position + pitchedSigns[shape as keyof typeof pitchedSigns]
          : signs[shape as keyof typeof signs]
    void operate({ type: 'sign', group, anchor, after, sign })
  }
}
function hear(result: Promise<Note | undefined>) {
  audition(result).catch(() => notify('Não foi possível reproduzir a nota.'))
}
function togglePlayback() {
  toggle(range.value).catch(() => notify('Não foi possível iniciar a reprodução de áudio.'))
}

watch([view, sidebar], async () => {
  await nextTick()
  if (view.value === 1 || inspecting.value) fit()
  if (view.value === 0) magnify(100)
})
watch(piece, () => {
  move(0)
  workspace.value?.scrollTo(0, 0)
})
watch([selected, score, view], async () => {
  if (applying.value) return
  await nextTick()
  workspace.value
    ?.querySelector('.selected')
    ?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
})
function keydown(event: KeyboardEvent) {
  if (printing.value || modal.value) return
  if (lyricStart.value !== undefined || inline.value || context.value) return
  if (removing.value) {
    if (event.key === 'Escape') removing.value = undefined
    return
  }
  if (sourceEditor.value?.shortcut(event)) return
  const chord = shortcutChord(event)
  const command = (Object.keys(shortcuts.value) as ShortcutAction[]).find(
    (id) => shortcuts.value[id] === chord,
  )
  // Um atalho escolhido pelo usuário tem prioridade sobre a busca de ações.
  if (!command && chord === 'Ctrl+Shift+P') {
    event.preventDefault()
    openSearch()
    return
  }
  const textInput =
    event.target instanceof HTMLInputElement ||
    event.target instanceof HTMLTextAreaElement ||
    event.target instanceof HTMLSelectElement
  if (
    command &&
    (!textInput ||
      (event.target instanceof HTMLTextAreaElement &&
        codeVisible.value &&
        ['new', 'open', 'save', 'print', 'metadata'].includes(command)))
  ) {
    const editing = !inspecting.value && view.value !== 2 && editable.value
    const commands: Record<ShortcutAction, () => void> = {
      new: () => {
        void load(true)
      },
      open: () => {
        void load()
      },
      save: () => {
        void save()
      },
      print: () => {
        void openPrint()
      },
      lyrics: () => {
        if (editing) editLyric(currentGroup.value)
      },
      keyboard: () => {
        if (editing) toggleKeyboard()
      },
      metadata: () => {
        if (editable.value && score.value) metadata.value = true
      },
      annotations: () => {
        if (editing) editAnnotations(currentGroup.value)
      },
    }
    event.preventDefault()
    commands[command]()
    return
  }
  if (event.key === 'Escape' && event.target instanceof HTMLElement) event.target.blur()
  if (event.key === 'Escape') {
    selectedBar.value = undefined
    keyboardEntry.value = false
    keyGeneration++
    chooseTool()
    return
  }
  if (
    event.target instanceof HTMLTextAreaElement &&
    codeVisible.value &&
    (event.ctrlKey || event.metaKey)
  ) {
    const key = event.key.toLowerCase()
    if (key === 'enter') void code.apply()
    else if (!pending.value && (key === 'z' || key === 'y'))
      void undo(key === 'y' || event.shiftKey)
    else return
    event.preventDefault()
    return
  }
  const typing = event.target instanceof HTMLInputElement
  if (
    typing ||
    event.target instanceof HTMLSelectElement ||
    event.target instanceof HTMLTextAreaElement
  )
    return
  const editing = !inspecting.value && view.value !== 2 && editable.value
  if (
    keyboardEntry.value &&
    !inspecting.value &&
    view.value !== 2 &&
    !event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    !event.shiftKey &&
    positions.includes(event.key) &&
    event.key.length === 1
  ) {
    event.preventDefault()
    if (!event.repeat && positions.indexOf(event.key) < 2 * score.value.lines + 5)
      keyboardNote(event.key)
    return
  }
  if (
    editing &&
    notes.value.length &&
    (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10'))
  ) {
    event.preventDefault()
    const rect = workspace.value?.querySelector('.selected .hit')?.getBoundingClientRect()
    openMenu({
      group: currentGroup.value,
      index: selected.value,
      x: rect?.right ?? 100,
      y: rect?.top ?? 100,
    })
    return
  }
  const actions: Record<string, () => void> = {
    ...(editing
      ? {
          a: () => {
            if (notes.value.length) span(0, notes.value.length - 1)
          },
          c: () => {
            if (note.value) selectionAction('copy')
          },
          x: () => {
            if (note.value) selectionAction('cut')
          },
          d: () => {
            if (note.value) selectionAction('duplicate')
          },
          v: () => selectionAction('paste'),
        }
      : {}),

    z: () => undo(event.shiftKey),
    y: () => undo(true),
    '=': () => magnify(zoom.value + 10),
    '+': () => magnify(zoom.value + 10),
    '-': () => magnify(zoom.value - 10),
    '0': () => magnify(100),
  }
  const notation: Record<string, () => void> = {
    ArrowUp: () => apply('step', 1),
    ArrowDown: () => apply('step', -1),
    ArrowLeft: () => move(selected.value - 1, event.shiftKey),
    ArrowRight: () => move(selected.value + 1, event.shiftKey),
    F2: () => {
      if (currentGroup.value >= 0) editInline(currentGroup.value)
    },
    Delete: () => apply('remove'),
    Backspace: () => apply('remove'),
    Insert: () => apply('insert'),
    ' ': togglePlayback,
  }
  const action =
    event.ctrlKey || event.metaKey
      ? actions[event.key.toLowerCase()]
      : editing && !event.altKey
        ? notation[event.key]
        : undefined
  if (action) {
    event.preventDefault()
    action()
  }
}

function openSearch() {
  closeMenu()
  closeInline()
  searching.value = true
}
function showPanel(value: typeof panel.value) {
  if (view.value > 1) view.value = 1
  panel.value = value
  sidebar.value = true
}
// Opções que antes só apareciam com o botão direito sobre a pauta.
function openOptions(index?: number) {
  const group = currentGroup.value
  if (!editable.value || group < 0) return
  const rect = workspace.value?.querySelector('.selected .hit')?.getBoundingClientRect()
  openMenu({ group, index, x: rect?.right ?? window.innerWidth / 2, y: rect?.top ?? 120 })
}
const menus = computed<Menu[]>(() => {
  const ready = editable.value && !!score.value
  const onSheet = view.value !== 2 && !inspecting.value
  const editing = ready && onSheet
  const noNote = !editing || !note.value
  const noGroup = !editing || currentGroup.value < 0
  const locked = pending.value || applying.value
  const keys = shortcuts.value
  return [
    {
      label: 'Arquivo',
      actions: [
        { label: 'Nova partitura', shortcut: keys.new, run: () => load(true) },
        { label: 'Abrir…', shortcut: keys.open, run: () => load() },
        {
          label: 'Buscar no GregoBase…',
          disabled: !editable.value,
          run: () => (gregobase.value = true),
        },
        {
          label: pages.value.length > 1 ? 'Salvar como pasta de GABCs…' : 'Salvar como GABC…',
          shortcut: format.value === 'gabc' ? keys.save : undefined,
          disabled: !editable.value || !pages.value.length,
          separator: true,
          run: () => saveAs('gabc'),
        },
        {
          label: 'Salvar como GLY…',
          shortcut: format.value === 'gly' ? keys.save : undefined,
          disabled: !editable.value,
          run: () => saveAs('gly'),
        },
        {
          label: 'Imprimir ou PDF vetorial…',
          shortcut: keys.print,
          disabled: !ready,
          separator: true,
          run: openPrint,
        },
        {
          label: 'Exportar em SVG…',
          disabled: !ready,
          run: () => exportScore('svg', engraving.value),
        },
        {
          label: 'Exportar em PNG…',
          disabled: !ready,
          run: () => exportScore('png', engraving.value),
        },
        {
          label: 'Exportar em PDF contínuo (imagem)…',
          disabled: !ready,
          run: () => exportScore('pdf', engraving.value),
        },
        {
          label: 'Exportar em LaTeX + GABC…',
          disabled: !ready,
          run: () => exportLatex(engraving.value),
        },
        {
          label: 'Metadados da peça…',
          shortcut: keys.metadata,
          disabled: !ready,
          separator: true,
          run: () => (metadata.value = true),
        },
      ],
    },
    {
      label: 'Editar',
      actions: [
        {
          label: 'Desfazer',
          shortcut: 'Ctrl+Z',
          disabled: !canUndo.value || !editable.value,
          run: () => undo(),
        },
        {
          label: 'Refazer',
          shortcut: 'Ctrl+Shift+Z',
          disabled: !canRedo.value || !editable.value,
          run: () => undo(true),
        },
        {
          label: 'Recortar',
          shortcut: 'Ctrl+X',
          disabled: noNote,
          separator: true,
          run: () => selectionAction('cut'),
        },
        {
          label: 'Copiar',
          shortcut: 'Ctrl+C',
          disabled: noNote,
          run: () => selectionAction('copy'),
        },
        {
          label: 'Colar',
          shortcut: 'Ctrl+V',
          disabled: !editing || !copied.value,
          run: () => selectionAction('paste'),
        },
        {
          label: 'Duplicar',
          shortcut: 'Ctrl+D',
          disabled: noNote,
          run: () => selectionAction('duplicate'),
        },
        { label: 'Excluir', shortcut: 'Delete', disabled: noNote, run: () => apply('remove') },
        {
          label: 'Selecionar tudo',
          shortcut: 'Ctrl+A',
          disabled: noNote,
          run: () => span(0, notes.value.length - 1),
        },
        {
          label: 'Subir a altura',
          shortcut: '↑',
          disabled: noNote,
          separator: true,
          run: () => apply('step', 1),
        },
        { label: 'Descer a altura', shortcut: '↓', disabled: noNote, run: () => apply('step', -1) },
        {
          label: 'Editar letra…',
          shortcut: keys.lyrics,
          disabled: !editing || !fields.value.length,
          separator: true,
          run: () => editLyric(currentGroup.value),
        },
        {
          label: 'Anotações da sílaba…',
          shortcut: keys.annotations,
          disabled: noGroup,
          run: () => editAnnotations(currentGroup.value),
        },
        {
          label: 'Unir com a próxima sílaba',
          disabled: noGroup || currentGroup.value + 1 >= (score.value?.groups.length ?? 0),
          run: () => operate({ type: 'join', group: currentGroup.value }),
        },
        {
          label: 'Opções da nota e do neuma…',
          shortcut: 'Shift+F10',
          disabled: noNote,
          run: () => openOptions(selected.value),
        },
        {
          label: 'Opções da sílaba (dividir, comentar)…',
          disabled: noGroup,
          run: () => openOptions(),
        },
      ],
    },
    {
      label: 'Inserir',
      actions: [
        {
          label: 'Nota depois da selecionada',
          shortcut: 'Insert',
          disabled: noNote,
          run: () => apply('insert'),
        },
        {
          label: 'Entrada por teclado',
          shortcut: keys.keyboard,
          disabled: !editing,
          checked: keyboardEntry.value,
          run: toggleKeyboard,
        },
        {
          label: 'Neumas NABC…',
          disabled: !ready || inspecting.value,
          run: () => showPanel('nabc'),
        },
        ...(Object.keys(tools) as Tool[]).map((id, i) => ({
          label: { ...tools, ...shapeLabels }[id],
          disabled: !editing || !engraving.value.notes,
          checked: tool.value === id,
          separator: i === 0,
          run: () => chooseTool(id),
        })),
      ],
    },
    {
      label: 'Exibir',
      actions: [
        ...views.map((item, i) => ({
          label: item.label,
          checked: view.value === i,
          disabled: locked && i !== 1 && i !== 2,
          run: () => (view.value = i),
        })),
        {
          label: 'Painel lateral',
          checked: sidebar.value,
          disabled: inspecting.value || view.value === 2,
          separator: true,
          run: () => (sidebar.value = !sidebar.value),
        },
        { label: 'Paletas', disabled: inspecting.value, run: () => showPanel('notes') },
        { label: 'Aparência…', disabled: inspecting.value, run: () => showPanel('style') },
        {
          label: 'Referência (PDF ou imagem)',
          checked: reference.value,
          run: () => (reference.value = !reference.value),
        },
        {
          label: 'Aumentar zoom',
          shortcut: 'Ctrl++',
          disabled: view.value === 2,
          separator: true,
          run: () => magnify(zoom.value + 10),
        },
        {
          label: 'Diminuir zoom',
          shortcut: 'Ctrl+-',
          disabled: view.value === 2,
          run: () => magnify(zoom.value - 10),
        },
        {
          label: 'Zoom em 100%',
          shortcut: 'Ctrl+0',
          disabled: view.value === 2,
          run: () => magnify(100),
        },
        { label: 'Ajustar à largura', disabled: view.value === 2, run: fit },
      ],
    },
    {
      label: 'Ouvir',
      actions: [
        {
          label: playing.value ? 'Pausar' : 'Reproduzir',
          shortcut: 'Espaço',
          disabled: !notes.value.length,
          run: togglePlayback,
        },
        { label: 'Voltar ao início', disabled: !notes.value.length, run: () => move(0) },
      ],
    },
    {
      label: 'Ajuda',
      actions: [
        { label: 'Buscar ações…', shortcut: 'Ctrl+Shift+P', run: openSearch },
        { label: 'Como fazer', run: () => (help.value = true) },
        { label: 'Configurar atalhos…', run: () => (shortcutDialog.value = true) },
      ],
    },
  ]
})
onMounted(() => {
  window.addEventListener('keydown', keydown)
  getCurrentWindow().onCloseRequested(async (event) => {
    event.preventDefault()
    if (
      !busy.value &&
      (await confirmDiscard(
        !!inline.value ||
          !!context.value ||
          lyricMenu.value?.changed ||
          metadata.value ||
          annotationGroup.value !== undefined,
      ))
    ) {
      if (!recovery.value) discardRecovery()
      await getCurrentWindow().destroy()
    }
  })
})
</script>

<template>
  <div v-if="recovery" class="advanced-back">
    <section
      class="advanced-dialog"
      role="dialog"
      aria-label="Recuperar trabalho"
      aria-modal="true"
    >
      <header><strong>Recuperar trabalho não salvo?</strong></header>
      <div class="advanced-body">
        <p>{{ recovery.name }} · {{ new Date(recovery.time).toLocaleString('pt-BR') }}</p>
        <small
          >O arquivo original não foi alterado.
          {{ recovery.draft !== null ? 'A cópia também contém um rascunho GABC.' : '' }}</small
        >
        <p v-if="notice" role="alert">{{ notice }}</p>
      </div>
      <footer>
        <button :disabled="busy" @click="discardRecovery">Descartar cópia</button
        ><button :disabled="busy" @click="recover">Recuperar</button>
      </footer>
    </section>
  </div>
  <ShortcutEditor
    v-if="shortcutDialog"
    :shortcuts="shortcuts"
    @close="shortcutDialog = false"
    @save="saveShortcuts"
  />
  <MetadataEditor
    v-if="metadata && score"
    :score="score"
    :busy="busy"
    :notice="notice"
    @close="metadata = false"
    @save="saveMetadata"
  />
  <AnnotationEditor
    v-if="annotationGroup !== undefined && score"
    :lyric="score.groups[annotationGroup].lyric"
    :busy="busy"
    :notice="notice"
    @close="annotationGroup = undefined"
    @save="saveAnnotations"
  />
  <CommandPalette v-if="searching" :menus="menus" @close="searching = false" />
  <header :inert="printing || modal">
    <div class="tools files">
      <div class="brand"><img src="./logo.svg" alt="" width="27" />Notker</div>
      <MenuBar :menus="menus" />
      <span class="divider" />
      <button :title="'Abrir (' + shortcuts.open + ')'" @click="load()"><FolderOpen /></button>
      <button :title="'Salvar (' + shortcuts.save + ')'" :disabled="busy" @click="save()">
        <Save />
      </button>
      <button title="Desfazer (Ctrl+Z)" :disabled="!canUndo || !editable" @click="undo()">
        <Undo2 />
      </button>
      <button title="Refazer (Ctrl+Shift+Z)" :disabled="!canRedo || !editable" @click="undo(true)">
        <Redo2 />
      </button>
      <button title="Buscar ações (Ctrl+Shift+P)" @click="openSearch"><Search /></button>
    </div>
    <nav>
      <button
        v-for="(item, i) in views"
        :key="item.label"
        :class="{ active: view === i }"
        :disabled="(pending || applying) && i !== 1 && i !== 2"
        @click="view = i"
        :title="item.label"
      >
        <component :is="item.icon" :size="16" /><span>{{ item.label }}</span>
      </button>
    </nav>
    <div class="tools transport">
      <button title="Voltar ao início" @click="move(0)" :disabled="!notes.length">
        <SkipBack fill="currentColor" :size="16" />
      </button>
      <button
        class="play"
        :title="playing ? 'Pausar (Espaço)' : 'Reproduzir (Espaço)'"
        @click="togglePlayback"
        :disabled="!notes.length"
      >
        <component :is="playing ? Pause : Play" fill="currentColor" :size="17" />
      </button>
      <span class="divider" />
      <label class="tempo" title="Andamento em batidas por minuto"
        ><Music2 :size="16" /><input
          type="number"
          min="30"
          max="240"
          :value="tempo"
          @change="updateTempo"
        />BPM</label
      >
    </div>
  </header>

  <main :inert="printing || modal">
    <aside v-if="inspecting" id="inspector"></aside>
    <aside v-else-if="sidebar && view !== 2">
      <div class="bar">
        <button :aria-pressed="panel === 'notes'" @click="panel='notes'">Paletas</button>
        <button :aria-pressed="panel === 'nabc'" title="Inserir neumas NABC" @click="panel='nabc'"><span>NABC</span></button>
        <button :aria-pressed="panel === 'style'" @click="panel='style'">
          <SlidersHorizontal :size="14" />Aparência
        </button>
        <button title="Ocultar painel" @click="sidebar = false"><X :size="16" /></button>
      </div>
      <div class="scroll" v-show="panel==='notes'">
        <Palette
          :note="editable ? note : undefined"
          :tool="tool"
          :can-insert="editable && !!score && engraving.notes"
          @drag="dragFromPalette"
          @drop-end="finishDrop"
          @tool="chooseTool"
          @edit="apply"
        />
      </div>
      <NabcTools v-if="panel==='nabc' && score" :score="score" :engraving="engraving" :tool="nabcTool"
        :group="currentGroup" :selected="selected" :disabled="!editable" @choose="chooseNabc" @insert="insertNabc"/>
      <div class="scroll" v-if="panel==='style'">
        <EngravingPanel v-model="engraving" :score="score ?? undefined" />
      </div>
    </aside>
    <div class="editor">
      <div class="bar">
        <button
          v-if="!inspecting && !sidebar && view !== 2"
          title="Mostrar painel"
          @click="sidebar = true"
        >
          <PanelLeft />
        </button>
        <div class="tab">
          <FileMusic :size="16" /><span>{{ name }}</span
          ><i v-if="dirty" title="Alterações não salvas" />
        </div>
        <select
          v-if="pages.length > 1"
          v-model.number="piece"
          :disabled="!editable"
          aria-label="Peça"
        >
          <option v-for="(p, i) in pages" :key="i" :value="i">{{ i + 1 }} · {{ p.title }}</option>
        </select>
        <button
          :title="'Editar cabeçalhos GABC (' + shortcuts.metadata + ')'"
          :disabled="!editable || !score"
          @click="metadata = true"
        >
          Metadados
        </button>
        <div v-if="view !== 2 && !inspecting" class="tools edit">
          <button
            v-if="tool || nabcTool"
            class="inserting"
            title="Voltar à seleção (Esc)"
            @click="chooseTool()"
          >
            <MousePointer2 /> <span>Inserindo {{ tool ? tools[tool] : 'NABC ' + nabcTool?.code }} · Esc</span>
          </button>
          <button
            :aria-pressed="erasing"
            :disabled="!editable"
            title="Borracha: clique em notas e barras para apagar (Esc sai)"
            @click="toggleEraser"
          >
            <Eraser :size="16" /><span>Borracha</span>
          </button>
          <button
            :disabled="!editable || currentGroup < 0"
            title="Abrir a sílaba selecionada em uma janela"
            @click="lockSyllable"
          >
            <Maximize2 :size="16" /><span>Abrir sílaba</span>
          </button>
          <button
            v-if="copied && !range && !tool && !nabcTool"
            :disabled="!editable"
            :title="pasteTitle"
            @click="selectionAction('paste')"
          >
            <ClipboardPaste :size="16" /><span>Colar</span>
          </button>
          <button
            :aria-pressed="keyboardEntry"
            :disabled="!editable"
            :title="'Entrada sequencial por teclado (' + shortcuts.keyboard + ')'"
            @click="toggleKeyboard"
          >
            {{ keyboardEntry ? 'Teclado ativo' : 'Teclado' }}
          </button>
          <select
            v-if="keyboardEntry"
            v-model="keyboardShape"
            aria-label="Forma da entrada por teclado"
            @change="($event.target as HTMLElement).blur()"
          >
            <option v-for="(label, id) in simpleShapes" :key="id" :value="id">{{ label }}</option>
          </select>
          <button
            title="Adicionar nota (Insert)"
            @click="apply('insert')"
            :disabled="!editable || !note"
          >
            <SquarePlus /> <span>Nota</span>
          </button>
          <button
            :title="'Editar texto (' + shortcuts.lyrics + ')'"
            aria-haspopup="dialog"
            @click="editLyric(currentGroup)"
            :disabled="!editable || !fields.length"
          >
            <Type /> <span>Texto</span>
          </button>
          <span class="divider" />
          <button title="Subir nota (↑)" @click="apply('step', 1)" :disabled="!editable || !note">
            <ArrowUp />
          </button>
          <button title="Descer nota (↓)" @click="apply('step', -1)" :disabled="!editable || !note">
            <ArrowDown />
          </button>
          <button
            title="Excluir nota (Delete)"
            @click="apply('remove')"
            :disabled="!editable || !note"
          >
            <Trash2 :size="16" />
          </button>
        </div>
      </div>
      <form v-if="blank && view !== 2 && !inspecting" class="starter" @submit.prevent="createSyllables">
        <label for="starter">Comece pela letra:</label>
        <input id="starter" v-model="starter" placeholder="Ky-ri-e e-le-i-son" autocomplete="off" />
        <button :disabled="!editable || !starter.trim()">Criar sílabas</button>
      </form>
      <div v-if="view !== 2 && !inspecting && !keyboardEntry" class="guidance" aria-live="polite">
        {{ guidance }}
      </div>
      <div v-if="keyboardEntry" class="selection-bar tools">
        Digite posições GABC ({{ positions.slice(0, 2 * score.lines + 5) }}) para inserir depois da
        nota selecionada · Esc para sair
      </div>
      <div class="selection-bar tools" v-if="range && !inspecting && view !== 2">
        <strong>{{ range.first + 1 }}–{{ range.last + 1 }} · {{ count }} nota(s)</strong>
        <button title="Copiar (Ctrl+C)" @click="selectionAction('copy')">Copiar</button>
        <button title="Recortar (Ctrl+X)" @click="selectionAction('cut')">Recortar</button>
        <button :title="pasteTitle" :disabled="!copied" @click="selectionAction('paste')">
          Colar
        </button>
        <button title="Duplicar (Ctrl+D)" @click="selectionAction('duplicate')">Duplicar</button>
        <button title="Transpor para cima (↑)" @click="selectionAction('transpose', 1)">↑</button>
        <button title="Transpor para baixo (↓)" @click="selectionAction('transpose', -1)">↓</button>
        <button title="Excluir seleção (Delete)" @click="selectionAction('delete')">
          <Trash2 :size="14" />
        </button>
        <button title="Limpar seleção (Esc)" @click="move(selected)"><X :size="15" /></button>
      </div>
      <div class="panes">
        <div
          v-if="view !== 2"
          class="workspace"
          :inert="pending || applying"
          ref="workspace"
          @pointerdown.capture="leaveForSheet"
          @wheel.ctrl.prevent="wheelZoom"
          @pointerdown="pan"
        >
          <Sheet
            v-if="score"
            :score="score"
            :engraving="engraving"
            :inspect="inspecting"
            :selected="selectedBar ? -1 : selected"
            :selected-bar="selectedBar?.symbol"
            @bar="selectBar"
            :erasing="erasing"
            @erase="erase"
            :tool="tool"
            :nabc-tool="nabcTool"
            @insert-nabc="insertNabc"
            :preview-step="
              editable && !inline && !context && lyricStart === undefined ? previewStep : undefined
            "
            @shift="shiftNote"
            @hint="noteHint = $event"
            @error="notify"
            @insert="place"
            @hover="hover = $event"
            @cancel="chooseTool()"
            :zoom="zoom"
            @select="move"
            ref="sheet"
            :palette-drag="paletteDrag"
            :inline="inlineTarget"
            :range="range"
            :anchor="anchor"
            :highlight="highlight"
            @span="span"
            @context="openMenu"
            @nabc="operate"
            @drop-action="onNote"
            @lyric="editInline"
          />
          <p v-else-if="editable" class="muted">Nenhuma peça para exibir. Abra uma partitura.</p>
        </div>
        <GabcEditor
          v-if="codeVisible && score"
          ref="sourceEditor"
          :key="piece"
          :class="{ split: view === 1 }"
          :text="code.text.value"
          :groups="code.groups.value"
          :selected="selected"
          :range="range"
          @navigate="navigateCode"
          :ready="code.ready.value"
          :converted="code.converted.value"
          :error="code.error.value"
          :pending="pending"
          :busy="busy"
          :applying="applying"
          @input="code.input"
          @apply="code.apply"
          @reset="code.reset"
        />
        <p v-else-if="view === 2" class="muted">Abra um arquivo com uma peça.</p>
        <ReferencePanel v-if="reference" @close="reference = false" />
      </div>
      <div v-if="notice && !context" role="status" class="notice">{{ notice }}</div>
      <div v-else-if="recoveryWarning" role="status" class="notice">{{ recoveryWarning }}</div>
    </div>
  </main>

  <HelpDialog v-if="help" @close="help = false" />

  <GregoBaseSearch
    v-if="gregobase"
    :busy="busy"
    :notice="notice"
    @open="chooseChant"
    @close="gregobase = false"
  />

  <SyllableWindow
    v-if="lockedGroup !== undefined && score?.groups[lockedGroup]"
    :score="score"
    :group="lockedGroup"
    :engraving="engraving"
    :selected="selected"
    :busy="busy"
    :preview-step="previewStep"
    @insert="place"
    @erase="erase"
    @select="move"
    @shift="shiftNote"
    @undo="undo()"
    @play="playRange"
    @close="lockedGroup = undefined"
  />

  <ScoreMenu
    v-if="context && score"
    :target="context"
    :engraving="engraving"
    :score="score"
    :busy="busy"
    :notice="notice"
    @close="closeMenu"
    @edit="onNote"
    @highlight="highlight = $event"
    @span="span"
    @lyric="editInline"
    @annotations="editAnnotations"
    @change="operate"
  />
  <div v-if="inline" class="inline-back" @pointerdown.self="closeInline">
    <InlineLyric
      :key="inline.group"
      :lyric="score.groups[inline.group].lyric"
      :x="inline.x"
      :y="inline.y"
      :busy="busy"
      @navigate="navigateInline"
      @close="closeInline"
      @save="saveInline"
    />
  </div>
  <div v-if="removing" class="remove-back" @pointerdown.self="removing = undefined">
    <section
      role="alertdialog"
      aria-modal="true"
      aria-label="Conferir seleção"
      @keydown.tab.prevent="cycleConfirm"
    >
      <h3>{{ removing === 'cut' ? 'Recortar' : 'Excluir' }} {{ count }} nota(s)?</h3>
      <p>{{ affected.map((g) => g.lyric || '∅').join(' · ') }}</p>
      <p>
        A letra, os sinais de pauta e
        {{ affected.reduce((n, g) => n + g.comments.length, 0) }} comentário(s) ficam no lugar.
      </p>
      <p v-if="affected.some((g) => g.nabc)">
        Confira o alinhamento da transcrição NABC preservada.
      </p>
      <div class="tools">
        <button ref="cancelRemove" @click="removing = undefined">Cancelar</button
        ><button ref="approveRemove" @click="confirmRemove">
          {{ removing === 'cut' ? 'Recortar' : 'Excluir' }}
        </button>
      </div>
    </section>
  </div>
  <LyricsMenu
    v-if="lyricStart !== undefined"
    ref="lyricMenu"
    :fields="fields"
    :start="lyricStart"
    :busy="busy"
    :save="setLyrics"
    :notice="notice"
    @close="closeLyrics"
  />
  <footer :inert="printing">
    <span v-if="view !== 2" class="format">{{ format.toUpperCase() }}</span>
    <span
      v-if="score?.nabc"
      :title="
        (score.nabcLines ?? 0) > 2
          ? 'Só as duas primeiras camadas são desenhadas. As demais são preservadas.'
          : 'Use a aba NABC para inserir ou clique no neuma para editar.'
      "
      ><CircleAlert :size="14" />
      {{
        (score.nabcLines ?? 0) > 2
          ? 'NABC · 2 de ' + score.nabcLines
          : dirty
            ? 'Revisar NABC'
            : 'NABC'
      }}</span
    >
    <button
      v-if="issues.length"
      class="nabc-issue"
      :disabled="!editable"
      :title="'Revisar campo NABC sem desenho · ' + issues[issueIndex]?.codes.join(', ')"
      @click="reviewNabc"
    >
      {{ issues.length }} {{ issues.length === 1 ? 'campo sem desenho' : 'campos sem desenho' }} ›
    </button>
    <span v-if="dirty">Não salvo</span>
    <span v-else><Check :size="14" /> Sem alterações</span>
    <span v-if="range" class="position"
      >Notas {{ range.first + 1 }}–{{ range.last + 1 }} · {{ count }} selecionada(s)</span
    >
    <span v-else-if="tool && hover" class="position">
      <Music2 :size="14" />{{ tools[tool] }} · {{ destination }}
    </span>
    <span v-else-if="noteHint && view !== 2" class="position">
      <Music2 :size="14" />{{ noteHint }}
    </span>
    <span v-else-if="note" class="position"
      ><Music2 :size="14" />{{ pitchNames[note.pitch ?? ''] || note.position }} · {{ note.shape }}
      <span class="divider" /> Nota {{ selected + 1 }} de {{ notes.length }}</span
    >
    <span v-if="recording" class="recording" title="Cliques, teclas e partitura estão sendo registrados">● Gravando teste</span>
    <div class="tools zoom" v-if="view !== 2">
      <button title="Ajustar à largura" @click="fit"><Scan :size="16" /></button>
      <span class="divider" />
      <button title="Diminuir zoom" @click="magnify(zoom - 10)"><Minus :size="16" /></button>
      <input type="range" min="30" max="250" v-model.number="zoom" aria-label="Zoom" />
      <button title="Aumentar zoom" @click="magnify(zoom + 10)"><Plus :size="16" /></button>
      <button title="Restaurar zoom (Ctrl+0)" @click="magnify(100)">{{ zoom }}%</button>
    </div>
  </footer>
  <PrintPreview
    v-if="printing"
    :scores="pages"
    :piece="piece"
    :name="name"
    :engraving="engraving"
    @close="printing = false"
  />
</template>

<style scoped>
.recording {
  color: #b3261e;
  font-weight: 600;
}
</style>

<style scoped>
.starter,
.guidance {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 5px 14px;
  background: #24262b;
  color: #c9ced8;
  font-size: 12px;
}
.starter {
  padding-block: 9px;
  font-size: 13px;
  background: #2b3548;
}
.starter input {
  flex: 1;
  max-width: 420px;
  padding: 5px 9px;
}
.starter button {
  padding: 5px 12px;
  background: #4a6da8;
  color: white;
}
.tools.edit {
  overflow-x: auto;
}
</style>
