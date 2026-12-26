<script setup lang="ts">
import {
  computed,
  defineAsyncComponent,
  nextTick,
  onBeforeUnmount,
  onMounted,
  provide,
  ref,
  shallowRef,
  watch,
} from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
  ArrowDown,
  ArrowUp,
  ClipboardPaste,
  CodeXml,
  Columns2,
  Feather,
  Heading,
  MessageSquareText,
  Palette as PaletteIcon,
  PanelLeftClose,
  PanelLeftOpen,
  PanelTop,
  Eraser,
  Languages,
  Maximize2,
  FileMusic,
  FolderOpen,
  Keyboard,
  Minus,
  MousePointer2,
  Music2,
  Pause,
  Play,
  Plus,
  Redo2,
  Save,
  Scan,
  ScanSearch,
  SkipBack,
  Trash2,
  Undo2,
  X,
  Type,
  SquarePlus,
  Search,
} from '@lucide/vue'
import GabcEditor from './GabcEditor.vue'
import MetadataEditor from './MetadataEditor.vue'
import AnnotationEditor from './AnnotationEditor.vue'
import AboveEditor from './AboveEditor.vue'
import TranslationEditor from './TranslationEditor.vue'
import { withAbove } from './above'
import { erasure, type EraseTarget } from './eraser'
import type { HeaderChange } from './headings'
import type { LyricChange } from './lyrics'
import { setSection } from './panelSections'
import CommentEditor from './CommentEditor.vue'
import CleanDialog from './CleanDialog.vue'
import type { Clean } from './clean'
import type { Engraving } from './engraving'
import PresetPicker from './PresetPicker.vue'
import TourGuide from './TourGuide.vue'
import { markTour, tourSeen } from './tour'
import { useStyles } from './useStyles'
import { sectionIcons } from './paletteSections'
import SettingsDialog, { type SettingsSection } from './SettingsDialog.vue'
import { clampTempo, readPreferences, startViews, symbolDot } from './preferences'
import { readShortcuts, shortcutChord, type ShortcutAction, type Shortcuts } from './shortcuts'
import InlineLyric from './InlineLyric.vue'
import ScoreMenu from './ScoreMenu.vue'
import PrintPreview from './PrintPreview.vue'
import Sheet from './Sheet.vue'
import { pitchedSigns, shapeLabels } from './summary'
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
  untitled,
  plainText,
  simpleShapes,
  type Action,
  type Tool,
  tools,
  signs,
  groupControls,
  glySupport,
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
import WelcomeScreen from './WelcomeScreen.vue'
import HelpDialog from './HelpDialog.vue'
import AboutDialog from './AboutDialog.vue'
import FeedbackDialog from './FeedbackDialog.vue'
import NoticeToast from './NoticeToast.vue'
import type { FeedbackKind } from './feedback'
import type { Guide } from './GuidePanel.vue'
import MenuBar from './MenuBar.vue'
import CommandPalette from './CommandPalette.vue'
import type { Menu } from './actions'
import { applyTheme, readTheme, themes, type Theme } from './theme'

const preferences = ref(readPreferences())
const view = ref(Object.keys(startViews).indexOf(preferences.value.view))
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
  failed,
  lastError,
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
  welcome,
  startWithLyrics,
  save: write,
  recent,
  openRecent,
  incoming,
  openIncoming,
  opened,
  exportScore,
  exportLatex,
  previewStep,
  edit,
  insert,
  setLyrics,
  setMetadata,
  select,
  undo: history,
  notify,
  fail,
  dismiss,
} = useDocument(codeVisible, preferences.value.start === 'welcome')
const { pending, applying } = code
const sourceEditor = ref<InstanceType<typeof GabcEditor>>()
const { playing, tempo, toggle, stop, audition } = usePlayback(
  notes,
  selected,
  preferences.value.tempo,
)
const recording = useSession(score, notice)
const views = [
  { label: 'Partitura', icon: FileMusic },
  { label: 'Dividido', icon: Columns2 },
  { label: 'Código', icon: CodeXml },
  { label: 'Inspecionar', icon: ScanSearch },
]
const inspecting = computed(() => view.value === 3)
// Recolhido, o painel lateral continua visível como uma faixa de ícones.
const sidebar = computed({
  get: () => preferences.value.sidebar,
  set: (sidebar) => (preferences.value = { ...preferences.value, sidebar }),
})
provide(
  symbolDot,
  computed(() => preferences.value.symbolDot),
)
const theme = ref(readTheme())
function chooseTheme(value: Theme) {
  theme.value = value
  applyTheme(value)
  try {
    localStorage.setItem('notker.theme', value)
  } catch {
    notify('O tema será mantido só nesta sessão.')
  }
}
watch(preferences, (value, old) => {
  if (value.tempo !== old.tempo) tempo.value = value.tempo
  try {
    localStorage.setItem('notker.preferences', JSON.stringify(value))
  } catch {
    notify('As configurações serão mantidas só nesta sessão.')
  }
})
const styles = useStyles(
  score,
  computed(() => opened.value + ':' + piece.value),
  editable,
  setMetadata,
  notify,
)
const { engraving, general, presets, own } = styles
async function undo(redo = false) {
  await styles.flush()
  await history(redo)
}
const panel = ref<'notes' | 'nabc' | 'style'>('notes')
const nabcTool = ref<NabcTool>()
const paletteOpen = ref(Object.keys(sectionIcons))
const paletteScroll = ref<HTMLElement>()
async function showSection(name: string) {
  showPanel('notes')
  if (!paletteOpen.value.includes(name)) paletteOpen.value = [...paletteOpen.value, name]
  await nextTick()
  paletteScroll.value
    ?.querySelector('[data-section="' + name + '"]')
    ?.scrollIntoView({ block: 'start' })
}
const tool = ref<Tool>()
const erasing = ref(false)
const reference = ref(false)
const lockedGroup = ref<number>()
const syllable = ref<InstanceType<typeof SyllableWindow>>()
const syllableZoom = ref(300)
// As ferramentas só mudam de lugar depois que a janela da sílaba existe.
// O destino do Teleport muda junto, porque o Vue só o procura de novo nesse caso.
const docked = computed(() => lockedGroup.value !== undefined && !!syllable.value)
const gregobase = ref(false)
const help = ref(false)
const about = ref(false)
const feedback = ref<FeedbackKind>()
// O tutorial fica ao lado da pauta para ser seguido com o app em uso.
const GuidePanel = defineAsyncComponent(() => import('./GuidePanel.vue'))
const guide = ref<Guide>()
function openTutorial() {
  help.value = false
  guide.value = 'tutorial'
}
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
    const bar = selectedBar.value?.symbol.kind === 'break' ? undefined : selectedBar.value
    const group =
      bar?.group ??
      lockedGroup.value ??
      (currentGroup.value >= 0 ? currentGroup.value : empty >= 0 ? empty : score.value.groups.length)
    stop()
    await listen(insert({
      group,
      anchor: activeNote.value && !bar ? selected.value : null,
      after: true,
      position,
      shape,
      bar: bar?.ordinal,
    })).catch(() => fail('Não foi possível reproduzir a nota.'))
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
  if (slot.bar !== undefined) return target + (slot.after ? ' · depois' : ' · antes') + ' da barra'
  if (slot.anchor === null) return target
  return target + (slot.after ? ' · depois da nota ' : ' · antes da nota ') + (slot.anchor + 1)
})
// O leitor de tela não percorre a pauta em SVG. Anuncie a nota ou o trecho selecionado.
const announcement = ref('')
watch([note, range, playing, view], () => {
  if (playing.value) return
  if (view.value === 2 || document.activeElement instanceof HTMLTextAreaElement) {
    announcement.value = ''
  } else if (range.value) {
    announcement.value = `Trecho selecionado: notas ${range.value.first + 1} a ${range.value.last + 1}`
  } else if (note.value) {
    const lyric = plainText(score.value.groups[currentGroup.value]?.lyric ?? '')
    announcement.value =
      `Nota ${selected.value + 1} de ${notes.value.length}: ` +
      (pitchNames[note.value.pitch ?? ''] || note.value.position) +
      ', ' +
      note.value.shape +
      (lyric ? ', sílaba ' + lyric : '')
  } else announcement.value = ''
})
// Salvar grava no arquivo aberto; "Salvar como" escolhe outro destino ou formato.
async function save(target = format.value, choose = false) {
  if (pending.value) await code.apply()
  await styles.flush()
  await write(target, choose)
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
/** 'title' abre para dar ou corrigir o título; 'data', para os demais dados. */
const metadata = ref<'title' | 'data'>()
const annotationGroup = ref<number>()
const aboveTarget = ref<{ group: number; note?: number }>()
const translating = ref(false)
const commentGroup = ref<number>()
const cleaning = ref(false)
const tour = ref(false)
const invite = ref(!tourSeen())
const settings = ref<SettingsSection>()
const shortcuts = ref(readShortcuts())
const dialog = computed(
  () =>
    !!metadata.value ||
    commentGroup.value !== undefined ||
    cleaning.value ||
    tour.value ||
    gregobase.value ||
    help.value ||
    about.value ||
    !!feedback.value ||
    annotationGroup.value !== undefined ||
    !!aboveTarget.value ||
    translating.value ||
    !!settings.value ||
    searching.value ||
    !!recovery.value,
)
const modal = computed(() => dialog.value || lockedGroup.value !== undefined)
function saveShortcuts(value: Shortcuts) {
  shortcuts.value = value
  try {
    localStorage.setItem('notker.shortcuts', JSON.stringify(value))
  } catch {
    notify('Os atalhos serão mantidos só nesta sessão.')
  }
}
function openSettings(section: SettingsSection = 'general') {
  closeMenu()
  closeInline()
  settings.value = section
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
function editAbove(group: number, note?: number) {
  if (!editable.value || !score.value?.groups[group]) return
  closeMenu()
  aboveTarget.value = { group, note }
}
async function saveAbove(text: string) {
  if (!aboveTarget.value) return
  const { group, note } = aboveTarget.value
  const { lyric, joined } = score.value.groups[group]
  const saved =
    note === undefined
      ? await setLyrics([{ group, lyric: withAbove(lyric, text), joined }])
      : await change({
          type: 'noteExtra',
          index: note,
          kind: 'above',
          value: text && '[alt:' + text + ']',
        })
  if (saved) aboveTarget.value = undefined
}
function styleAbove() {
  aboveTarget.value = undefined
  setSection('Textos', true)
  showPanel('style')
}
function translate() {
  if (!editable.value || !score.value) return
  closeMenu()
  annotationGroup.value = undefined
  translating.value = true
}
async function saveTranslation(changes: LyricChange[]) {
  if (!changes.length || (await setLyrics(changes))) translating.value = false
}
// Pelo painel, escrever um campo já o mostra na partitura.
async function changeHeading(changes: HeaderChange[]) {
  if ((await setMetadata(changes)) && changes.some((c) => c.value && c.value !== untitled))
    engraving.value.title = true
}
async function saveAnnotations(lyric: string) {
  const group = annotationGroup.value
  if (group === undefined) return
  if (await setLyrics([{ group, lyric, joined: score.value.groups[group].joined }]))
    annotationGroup.value = undefined
}
async function saveMetadata(changes: { name: string; value: string }[], style: Engraving) {
  if (changes.length && !(await setMetadata(changes))) return
  engraving.value = style
  metadata.value = undefined
}
function editComment(group: number) {
  if (!editable.value || !score.value?.groups[group]) return
  closeMenu()
  commentGroup.value = group
}
async function saveComment(group: number, comments: string[]) {
  if (await change({ type: 'comment', group, comments })) commentGroup.value = undefined
}
async function cleanScore(options: Clean) {
  stop()
  if (await change({ type: 'clean', options })) cleaning.value = false
}
// O tour mostra a janela com a peça aberta, ou com o exemplo a partir da tela inicial.
async function startTour() {
  if (welcome.value) await load(true, true)
  if (welcome.value || !score.value) return
  chooseTool()
  closeMenu()
  closeInline()
  guide.value = undefined
  view.value = 0
  workspace.value?.scrollTo(0, 0)
  await nextTick()
  tour.value = true
}
function endTour() {
  tour.value = invite.value = false
  markTour()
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
// As janelas mostram os próprios avisos: um erro antigo não deve reaparecer nelas.
watch(
  () => dialog.value || printing.value || lyricStart.value !== undefined,
  (open) => open && failed.value && dismiss(),
)
const fields = computed(() => lyricFields(score.value?.groups ?? []))
const currentGroup = computed(
  () =>
    score.value?.groups.findIndex((group) =>
      group.symbols.some((s) => s.kind === 'note' && s.index === selected.value),
    ) ?? -1,
)

// Com uma sílaba aberta, os comandos não alcançam as notas das outras.
const activeNote = computed(() =>
  lockedGroup.value === undefined || currentGroup.value === lockedGroup.value
    ? note.value
    : undefined,
)
const lockedRange = computed<Range | undefined>(() => {
  const group = lockedGroup.value === undefined ? undefined : score.value?.groups[lockedGroup.value]
  const inside = group?.symbols.filter((s) => s.kind === 'note') ?? []
  return inside.length ? { first: inside[0].index, last: inside.at(-1)!.index } : undefined
})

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
  dismiss()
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
// Barra ou quebra de linha selecionada na pauta. Outro clique, tecla de navegação ou edição a solta.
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
/** A quebra que já existe entre a sílaba atual e a seguinte, ou o lugar para uma nova. */
const lineBreak = computed(() => {
  const groups = score.value?.groups ?? []
  const from = selectedBar.value?.group ?? currentGroup.value
  if (from < 0) return
  const next = groups.findIndex(
    (g, i) => i > from && g.symbols.some((s) => s.kind === 'note' || s.kind === 'clef'),
  )
  for (let group = from; group < (next < 0 ? groups.length : next); group++) {
    const ordinal = groupControls(groups[group]).findIndex((s) => s.kind === 'break')
    if (ordinal >= 0) return { group, ordinal }
  }
  return next < 0 ? undefined : { group: next }
})
function toggleBreak() {
  const place = lineBreak.value
  if (!editable.value || lockedGroup.value !== undefined) return
  if (!place) return notify('Não há música depois desta sílaba para começar outra linha.')
  // A barra e o asterisco que seguem a sílaba ficam na mesma linha que ela.
  void operate(
    place.ordinal === undefined
      ? { type: 'sign', group: place.group, anchor: null, after: false, sign: 'z' }
      : { type: 'removeSign', group: place.group, ordinal: place.ordinal },
  )
}
async function chooseChant(id: number, clean: Clean) {
  stop()
  if (await openGregobase(id, clean)) gregobase.value = false
}
// Nada é desenhado até o Rust dizer se há um arquivo a abrir.
const editorOpen = computed(() => !welcome.value && opened.value > 0)
const starter = ref('')
const blank = computed(
  () =>
    !pending.value &&
    name.value === untitled + '.gabc' &&
    notes.value.length === 1 &&
    notes.value[0].position === 'g' &&
    fields.value.length === 1 &&
    fields.value[0].lyric === 'A',
)
function declineRecovery() {
  discardRecovery()
  if (blank.value && !dirty.value && preferences.value.start === 'welcome') welcome.value = true
}
async function createSyllables() {
  if (starter.value.trim() && (await startWithLyrics(starter.value))) starter.value = ''
}
// Diz o que dá para fazer com o que está selecionado agora.
const guidance = computed(() => {
  if (erasing.value) return 'Borracha: clique em qualquer elemento da folha para apagar só ele · Esc sai'
  if (tool.value) return 'Clique na pauta para inserir ' + tools[tool.value] + ' · Esc termina'
  if (selectedBar.value?.symbol.kind === 'break') return 'Quebra de linha selecionada · Delete ou Ctrl+Enter desfaz'
  if (selectedBar.value) return 'Barra selecionada · Delete apaga · Insert põe uma nota depois · ← → continua'
  if (range.value) return 'Trecho selecionado · Ctrl+C copia · ↑ ↓ transpõe · Delete apaga'
  if (!activeNote.value) return 'Escolha uma forma na paleta e clique na pauta'
  return 'Arraste a nota ou use ↑ ↓ para mudar a altura · Delete apaga · clique na sílaba para escrever'
})
function toggleEraser() {
  const next = !erasing.value
  chooseTool()
  keyboardEntry.value = false
  keyGeneration++
  erasing.value = next
}
async function erase(target: EraseTarget) {
  if (!editable.value || !score.value) return
  const found = erasure(target, score.value.groups)
  if (!found) return
  stop()
  if ('note' in found) {
    move(found.note)
    apply('remove')
  } else if ('headers' in found)
    await setMetadata(
      found.headers.map((name) => ({ name, value: name === 'name' ? untitled : null })),
    )
  else await change(found.operation)
}
function lockSyllable() {
  if (!editable.value || currentGroup.value < 0) return
  chooseTool()
  closeMenu()
  lockedGroup.value = currentGroup.value
  // A janela abre pronta para compor o melisma.
  if (engraving.value.notes) chooseTool('punctum')
}
function closeSyllable() {
  chooseTool()
  keyboardEntry.value = false
  keyGeneration++
  hover.value = undefined
  lockedGroup.value = undefined
}
watch(score, () => {
  const group = lockedGroup.value
  if (group === undefined) return
  if (!score.value?.groups[group]) return closeSyllable()
  // Desfazer ou colar pode levar a seleção para outra sílaba.
  const inside = lockedRange.value
  const { first, last } = range.value ?? { first: selected.value, last: selected.value }
  if (inside && (first < inside.first || last > inside.last)) select(inside.last)
})
watch([piece, name], () => {
  if (lockedGroup.value !== undefined) closeSyllable()
})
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
  if (lockedGroup.value !== undefined) lockedGroup.value = group
  const ns = target.symbols.filter((s) => s.kind === 'note')
  if (ns.length) {
    select(ns[0].index)
    highlight.value = { first: ns[0].index, last: ns.at(-1)!.index }
  }
  inlineTarget.value = group
  await nextTick()
  await nextTick()
  const point = syllable.value ? syllable.value.lyricPoint() : sheet.value?.lyricPoint(group)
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
  if (lockedGroup.value !== undefined && !activeNote.value) return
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

// Na janela da sílaba, a letra é escrita ali mesmo.
function openLyrics() {
  if (lockedGroup.value === undefined) editLyric(currentGroup.value)
  else void editInline(lockedGroup.value)
}

function closeLyrics(index?: number) {
  lyricStart.value = undefined
  if (index !== undefined) move(index)
}

function updateTempo(event: Event) {
  const input = event.target as HTMLInputElement
  tempo.value = clampTempo(Number(input.value))
  input.value = String(tempo.value)
}

function magnify(value: number) {
  zoom.value = Math.max(30, Math.min(250, Math.round(value)))
}
function zoomBy(step: number) {
  if (lockedGroup.value === undefined) magnify(zoom.value + step)
  else syllableZoom.value = Math.max(100, Math.min(500, syllableZoom.value + 2 * step))
}
function resetZoom() {
  if (lockedGroup.value === undefined) magnify(100)
  else syllableZoom.value = 300
}
// As setas passam pelas barras na ordem em que aparecem na pauta.
function stepOverBar(delta: number) {
  const stops = score.value.groups.flatMap((group, index) =>
    lockedGroup.value === undefined || lockedGroup.value === index
      ? group.symbols
          .filter((s) => s.kind === 'note' || s.kind === 'division')
          .map((symbol) => ({ group: index, symbol }))
      : [],
  )
  const bar = selectedBar.value
  const at = stops.findIndex(({ symbol }) =>
    bar ? symbol === bar.symbol : symbol.kind === 'note' && symbol.index === selected.value,
  )
  if (at < 0) return false
  const next = stops[at + delta]
  if (!next) return true
  if (next.symbol.kind === 'note') move(next.symbol.index)
  else {
    const { group, symbol } = next
    stop()
    selectedBar.value = {
      group,
      symbol,
      ordinal: groupControls(score.value.groups[group]).indexOf(symbol),
    }
  }
  return true
}
// As setas param nas pontas da sílaba aberta.
function step(delta: number, extend: boolean) {
  if (!extend && !range.value && stepOverBar(delta)) return
  const target = selected.value + delta
  const inside = lockedRange.value
  if (lockedGroup.value !== undefined && (!inside || target < inside.first || target > inside.last))
    return
  move(target, extend)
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
  if (bar && action === 'step') {
    // Uma barra não tem altura, e a nota vizinha não está selecionada.
    selectedBar.value = bar
    return
  }
  if (bar?.symbol.kind === 'break' && action === 'insert') return
  if (bar && action === 'insert') {
    if (editable.value)
      hear(
        insert({
          group: bar.group,
          anchor: null,
          bar: bar.ordinal,
          after: true,
          position: note.value?.position ?? 'g',
          shape: 'punctum',
        }),
      )
    return
  }
  if (bar && action === 'remove') {
    if (editable.value)
      void operate({ type: 'removeSign', group: bar.group, ordinal: bar.ordinal })
    return
  }
  if (lockedGroup.value !== undefined && !activeNote.value) return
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
function listen(result: Promise<Note | undefined>) {
  return preferences.value.audition ? audition(result) : result
}
function hear(result: Promise<Note | undefined>) {
  listen(result).catch(() => fail('Não foi possível reproduzir a nota.'))
}
function togglePlayback() {
  if (lockedGroup.value !== undefined && !lockedRange.value) return
  toggle(range.value ?? lockedRange.value).catch(() => fail('Não foi possível iniciar a reprodução de áudio.'))
}

watch([view, sidebar, () => !!guide.value], async () => {
  // O painel de ajuda é carregado na primeira abertura; espere a pauta encolher.
  if (guide.value) await import('./GuidePanel.vue')
  await nextTick()
  await nextTick()
  if (view.value !== 2) fit()
})
watch(opened, async () => {
  await nextTick()
  if (view.value !== 2) fit()
})
// O arquivo recebido espera o fim da operação ou do diálogo em andamento.
watch(
  () =>
    incoming.value &&
    !busy.value &&
    !printing.value &&
    !modal.value &&
    !removing.value &&
    !inline.value &&
    !context.value &&
    lyricStart.value === undefined,
  (ready) => ready && void openIncoming(),
)
watch(incoming, async (value) => {
  if (!value) return
  gregobase.value = false
  await nextTick()
  if (incoming.value) notify('Um arquivo espera para ser aberto. Conclua ou feche a janela atual.')
})
watch(piece, () => {
  move(0)
  workspace.value?.scrollTo(0, 0)
})
watch([selected, selectedBar, score, view], async () => {
  if (applying.value) return
  await nextTick()
  workspace.value
    ?.querySelector('.selected, .bar-selected')
    ?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
})
// O WebKit mantém :focus-visible após um clique se o teclado foi usado antes.
let tabbed = false
function trackFocus(event: Event) {
  if (event.type === 'pointerdown') tabbed = false
  else if ((event as KeyboardEvent).key === 'Tab') tabbed = true
}
function keydown(event: KeyboardEvent) {
  if (printing.value || dialog.value) return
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
  const locked = lockedGroup.value !== undefined
  if (!command && chord === 'Ctrl+Shift+P') {
    event.preventDefault()
    if (!locked) openSearch()
    return
  }
  if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key === ',') {
    event.preventDefault()
    openSettings()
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
        ['new', 'open', 'save', 'saveAs', 'print', 'metadata'].includes(command)))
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
      saveAs: () => {
        void save(format.value, true)
      },
      print: () => {
        void openPrint()
      },
      lyrics: () => {
        if (editing) openLyrics()
      },
      keyboard: () => {
        if (editing) toggleKeyboard()
      },
      metadata: () => {
        if (editable.value && score.value) metadata.value = 'data'
      },
      annotations: () => {
        if (editing) editAnnotations(lockedGroup.value ?? currentGroup.value)
      },
    }
    event.preventDefault()
    if (welcome.value ? ['new', 'open'].includes(command) : !locked || !['new', 'open', 'print'].includes(command))
      commands[command]()
    return
  }
  if (welcome.value) return
  if (event.key === 'Escape' && event.target instanceof HTMLElement) event.target.blur()
  if (event.key === 'Escape') {
    const active =
      tool.value || nabcTool.value || erasing.value || selectedBar.value || range.value
    if (locked && !textInput && !active && !keyboardEntry.value) return closeSyllable()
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
  // Quem chega a um botão com Tab espera que Espaço o acione. Depois de um clique com o
  // mouse, Espaço continua a tocar a peça.
  if (
    event.key === ' ' &&
    tabbed &&
    event.target instanceof HTMLElement &&
    event.target.matches('button, a[href], summary')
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
    const surface = locked ? document.querySelector('.stage') : workspace.value
    const rect = surface?.querySelector('.selected .hit')?.getBoundingClientRect()
    openMenu({
      group: lockedGroup.value ?? currentGroup.value,
      index: activeNote.value && selected.value,
      x: rect?.right ?? 100,
      y: rect?.top ?? 100,
    })
    return
  }
  const actions: Record<string, () => void> = {
    ...(editing
      ? {
          a: () => {
            const all = locked ? lockedRange.value : { first: 0, last: notes.value.length - 1 }
            if (all && notes.value.length) span(all.first, all.last)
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
          enter: toggleBreak,
        }
      : {}),

    z: () => undo(event.shiftKey),
    y: () => undo(true),
    '=': () => zoomBy(10),
    '+': () => zoomBy(10),
    '-': () => zoomBy(-10),
    '0': resetZoom,
  }
  const notation: Record<string, () => void> = {
    ArrowUp: () => apply('step', 1),
    ArrowDown: () => apply('step', -1),
    ArrowLeft: () => step(-1, event.shiftKey),
    ArrowRight: () => step(1, event.shiftKey),
    F2: () => {
      const group = lockedGroup.value ?? currentGroup.value
      if (group >= 0) editInline(group)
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
function openAppearance() {
  settings.value = undefined
  showPanel('style')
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
  const list: Menu[] = [
    {
      label: 'Arquivo',
      actions: [
        { label: 'Nova partitura', shortcut: keys.new, anytime: true, run: () => load(true) },
        { label: 'Abrir…', shortcut: keys.open, anytime: true, run: () => load() },
        {
          label: 'Buscar no GregoBase…',
          anytime: true,
          disabled: !editable.value,
          run: () => (gregobase.value = true),
        },
        {
          label: 'Salvar',
          shortcut: keys.save,
          disabled: busy.value || !pages.value.length,
          separator: true,
          run: () => save(),
        },
        {
          label: pages.value.length > 1 ? 'Salvar como pasta de GABCs…' : 'Salvar como GABC…',
          shortcut: format.value === 'gabc' ? keys.saveAs : undefined,
          disabled: !editable.value || !pages.value.length,
          run: () => save('gabc', true),
        },
        ...(glySupport
          ? [
              {
                label: 'Salvar como GLY…',
                shortcut: format.value === 'gly' ? keys.saveAs : undefined,
                disabled: !editable.value,
                run: () => save('gly', true),
              },
            ]
          : []),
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
          label: 'Título e dados da peça…',
          shortcut: keys.metadata,
          disabled: !ready,
          separator: true,
          run: () => (metadata.value = 'title'),
        },
        ...recent.value.map((file, i) => ({
          label: file.name + (file.folder ? ' — ' + file.folder : ''),
          disabled: busy.value,
          anytime: true,
          separator: !i,
          run: () => openRecent(file.path),
        })),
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
          label: 'Opções da sílaba (dividir, unir)…',
          disabled: noGroup,
          run: () => openOptions(),
        },
        {
          label: 'Retirar sinais (episemas, ij., asteriscos)…',
          disabled: !editing,
          separator: true,
          run: () => (cleaning.value = true),
        },
        {
          label: 'Configurações…',
          shortcut: 'Ctrl+,',
          anytime: true,
          separator: true,
          run: () => openSettings(),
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
          label: 'Quebra de linha depois da sílaba',
          shortcut: 'Ctrl+Enter',
          disabled: noGroup || !lineBreak.value,
          checked: lineBreak.value?.ordinal !== undefined,
          separator: true,
          run: toggleBreak,
        },
        {
          label: 'Texto acima da pauta…',
          disabled: noGroup,
          run: () => editAbove(currentGroup.value),
        },
        {
          label: 'Tradução da peça…',
          disabled: !editing || !notes.value.length,
          run: translate,
        },
        {
          label: 'Comentário na sílaba…',
          disabled: noGroup,
          run: () => editComment(currentGroup.value),
        },
        {
          label: 'Neumas NABC…',
          disabled: !ready || inspecting.value,
          run: () => showPanel('nabc'),
        },
        ...(Object.keys(tools) as Tool[]).map((id) => ({
          label: { ...tools, ...shapeLabels }[id],
          disabled: !editing || !engraving.value.notes,
          checked: tool.value === id,
          searchOnly: true,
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
        ...(Object.keys(themes) as Theme[]).map((id) => ({
          label: 'Tema ' + themes[id],
          checked: theme.value === id,
          searchOnly: true,
          anytime: true,
          run: () => chooseTheme(id),
        })),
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
        { label: 'Buscar ações…', shortcut: 'Ctrl+Shift+P', anytime: true, run: openSearch },
        { label: 'Tutorial', separator: true, anytime: true, run: () => (guide.value = 'tutorial') },
        { label: 'Manual', anytime: true, run: () => (guide.value = 'manual') },
        { label: 'Partitura de exemplo', anytime: true, run: () => load(true, true) },
        { label: 'Tour pela janela', anytime: true, run: startTour },
        { label: 'Como fazer', anytime: true, run: () => (help.value = true) },
        { label: 'Configurar atalhos…', searchOnly: true, anytime: true, run: () => openSettings('shortcuts') },
        { label: 'Configurar estilos…', searchOnly: true, anytime: true, run: () => openSettings('styles') },
        {
          label: 'Enviar sugestão ou problema…',
          separator: true,
          anytime: true,
          run: () => (feedback.value = 'suggestion'),
        },
        { label: 'Sobre o Notker', anytime: true, run: () => (about.value = true) },
      ],
    },
  ]
  if (!welcome.value) return list
  return list.map((menu) => ({
    ...menu,
    actions: menu.actions.map((a) => ({ ...a, disabled: a.disabled || !a.anytime })),
  }))
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', keydown)
  for (const type of ['keydown', 'pointerdown']) window.removeEventListener(type, trackFocus, true)
})
onMounted(() => {
  window.addEventListener('keydown', keydown)
  for (const type of ['keydown', 'pointerdown']) window.addEventListener(type, trackFocus, true)
  getCurrentWindow().onCloseRequested(async (event) => {
    event.preventDefault()
    await styles.flush()
    if (
      !busy.value &&
      (await confirmDiscard(
        !!inline.value ||
          !!context.value ||
          lyricMenu.value?.changed ||
          !!metadata.value ||
          commentGroup.value !== undefined ||
          !!aboveTarget.value ||
          translating.value ||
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
  <div v-if="recovery" class="overlay sc-backdrop">
    <section
      class="sc-dialog"
      role="dialog"
      aria-labelledby="recovery-title"
      aria-modal="true"
    >
      <h2 id="recovery-title" class="sc-dialog__title">Recuperar trabalho não salvo?</h2>
      <p class="sc-dialog__body">
        <span class="sc-serif">{{ recovery.name }}</span> ·
        {{ new Date(recovery.time).toLocaleString('pt-BR') }}
      </p>
      <p class="sc-dialog__body">
        O arquivo original não foi alterado.
        {{ recovery.draft !== null ? 'A cópia também contém um rascunho GABC.' : '' }}
      </p>
      <p v-if="notice" class="alert" role="alert">{{ notice }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn sc-btn--danger" :disabled="busy" @click="declineRecovery">
          Descartar cópia
        </button>
        <span class="sc-spacer" />
        <button class="sc-btn sc-btn--filled" :disabled="busy" @click="recover">Recuperar</button>
      </div>
    </section>
  </div>
  <SettingsDialog
    v-if="settings"
    v-model:preferences="preferences"
    v-model:style="general"
    :presets="presets"
    :own="own"
    @choose-preset="styles.choose($event, 'general')"
    @save-preset="styles.savePreset($event, general)"
    @rename-preset="styles.renamePreset"
    @remove-preset="styles.removePreset"
    :section="settings"
    :theme="theme"
    :score="!welcome"
    :shortcuts="shortcuts"
    @update:shortcuts="saveShortcuts"
    @theme="chooseTheme"
    @appearance="openAppearance"
    @close="settings = undefined"
  />
  <MetadataEditor
    v-if="metadata && score"
    :score="score"
    :engraving="engraving"
    :own="own"
    :title="metadata === 'title'"
    :busy="busy"
    :notice="notice"
    @close="metadata = undefined"
    @save="saveMetadata"
  />
  <AnnotationEditor
    v-if="annotationGroup !== undefined && score"
    :lyric="score.groups[annotationGroup].lyric"
    :busy="busy"
    :notice="notice"
    @close="annotationGroup = undefined"
    @save="saveAnnotations"
    @translate="translate"
  />
  <AboveEditor
    v-if="aboveTarget && score?.groups[aboveTarget.group]"
    :target="score.groups[aboveTarget.group]"
    :note="aboveTarget.note"
    :busy="busy"
    :notice="notice"
    @close="aboveTarget = undefined"
    @save="saveAbove"
    @style="styleAbove"
  />
  <TranslationEditor
    v-if="translating && score"
    :score="score"
    :busy="busy"
    :notice="notice"
    @close="translating = false"
    @save="saveTranslation"
  />
  <CommentEditor
    v-if="commentGroup !== undefined && score"
    :score="score"
    :group="commentGroup"
    :busy="busy"
    :notice="notice"
    @close="commentGroup = undefined"
    @save="saveComment"
    @go="commentGroup = $event"
  />
  <CleanDialog
    v-if="cleaning && score"
    :busy="busy"
    :notice="notice"
    @close="cleaning = false"
    @apply="cleanScore"
  />
  <TourGuide v-if="tour" @close="endTour" />
  <CommandPalette v-if="searching" :menus="menus" @close="searching = false" />
  <header class="app-head" :inert="printing || modal">
    <div class="sc-menubar">
      <img class="sc-menubar__brand" src="./logo.svg" alt="Notker" />
      <MenuBar :menus="menus" />
      <div v-if="editorOpen" class="sc-menubar__title" :title="name + ' · ' + format.toUpperCase()">
        <span class="sc-serif">{{ name }}</span>
        <span v-if="dirty" class="sc-menubar__state">— Editado</span>
      </div>
      <span
        v-if="recording"
        class="recording"
        title="Cliques, teclas e partitura estão sendo registrados"
        >● Gravando teste</span
      >
    </div>
    <div v-if="editorOpen" class="sc-toolbar">
      <div class="sc-seg views" data-tour="views" role="tablist" aria-label="Vista">
        <button
          v-for="(item, i) in views"
          :key="item.label"
          role="tab"
          :aria-selected="view === i"
          :aria-label="item.label"
          :disabled="(pending || applying) && i !== 1 && i !== 2"
          @click="view = i"
          :title="item.label"
        >
          <component :is="item.icon" /><span>{{ item.label }}</span>
        </button>
      </div>
      <select
        v-if="pages.length > 1"
        v-model.number="piece"
        class="sc-select piece"
        :disabled="!editable"
        aria-label="Peça"
      >
        <option v-for="(p, i) in pages" :key="i" :value="i">{{ i + 1 }} · {{ p.title }}</option>
      </select>
      <span class="sc-toolbar__sep" />
      <button
        class="sc-btn sc-btn--icon"
        aria-label="Abrir"
        :title="'Abrir (' + shortcuts.open + ')'"
        @click="load()"
      >
        <FolderOpen />
      </button>
      <button
        class="sc-btn sc-btn--icon"
        aria-label="Salvar"
        :title="'Salvar (' + shortcuts.save + ')'"
        :disabled="busy"
        @click="save()"
      >
        <Save />
      </button>
      <button
        class="sc-btn sc-btn--icon"
        aria-label="Desfazer"
        title="Desfazer (Ctrl+Z)"
        :disabled="!canUndo || !editable"
        @click="undo()"
      >
        <Undo2 />
      </button>
      <button
        class="sc-btn sc-btn--icon"
        aria-label="Refazer"
        title="Refazer (Ctrl+Shift+Z)"
        :disabled="!canRedo || !editable"
        @click="undo(true)"
      >
        <Redo2 />
      </button>
      <button
        class="sc-btn sc-btn--icon"
        data-tour="search"
        aria-label="Buscar ações"
        title="Buscar ações (Ctrl+Shift+P)"
        @click="openSearch"
      >
        <Search />
      </button>
      <span class="tool-group" data-tour="title">
        <button
          class="sc-btn sc-btn--icon"
          aria-label="Título e dados da peça"
          :title="'Título e dados da peça (' + shortcuts.metadata + ')'"
          :disabled="!editable || !score"
          @click="metadata = 'title'"
        >
          <Heading />
        </button>
        <template v-if="view !== 2 && !inspecting">
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Comentar a sílaba"
            title="Comentar a sílaba selecionada"
            :disabled="!editable || currentGroup < 0"
            @click="editComment(currentGroup)"
          >
            <MessageSquareText />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Texto acima da pauta"
            title="Texto acima da pauta, na sílaba selecionada"
            :disabled="!editable || currentGroup < 0"
            @click="editAbove(currentGroup)"
          >
            <PanelTop />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Tradução da peça"
            title="Tradução da peça"
            :disabled="!editable || !notes.length"
            @click="translate"
          >
            <Languages />
          </button>
        </template>
      </span>
      <template v-if="view !== 2 && !inspecting">
        <span class="sc-toolbar__sep" />
        <Teleport :to="docked ? '#syllable-actions' : 'body'" :disabled="!docked">
          <button
            class="sc-btn sc-btn--icon"
            data-tour="eraser"
            aria-label="Borracha"
            :aria-pressed="erasing"
            :disabled="!editable"
            title="Borracha: clique em qualquer elemento da folha para apagar (Esc sai)"
            @click="toggleEraser"
          >
            <Eraser />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Entrada por teclado"
            :aria-pressed="keyboardEntry"
            :disabled="!editable"
            :title="'Entrada sequencial por teclado (' + shortcuts.keyboard + ')'"
            @click="toggleKeyboard"
          >
            <Keyboard />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            v-if="!docked"
            aria-label="Abrir sílaba"
            :disabled="!editable || currentGroup < 0"
            title="Abrir a sílaba selecionada em uma janela"
            @click="lockSyllable"
          >
            <Maximize2 />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Editar texto"
            :title="'Editar texto (' + shortcuts.lyrics + ')'"
            aria-haspopup="dialog"
            @click="openLyrics"
            :disabled="!editable || !fields.length"
          >
            <Type />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Adicionar nota"
            title="Adicionar nota (Insert)"
            @click="apply('insert')"
            :disabled="!editable || !activeNote"
          >
            <SquarePlus />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Subir nota"
            title="Subir nota (↑)"
            @click="apply('step', 1)"
            :disabled="!editable || !activeNote"
          >
            <ArrowUp />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Descer nota"
            title="Descer nota (↓)"
            @click="apply('step', -1)"
            :disabled="!editable || !activeNote"
          >
            <ArrowDown />
          </button>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Excluir nota"
            title="Excluir nota (Delete)"
            @click="apply('remove')"
            :disabled="!editable || !activeNote"
          >
            <Trash2 />
          </button>
        </Teleport>
      </template>
      <span class="sc-toolbar__spacer" />
      <label class="tempo" title="Andamento em batidas por minuto"
        ><input
          class="sc-input"
          type="number"
          min="30"
          max="240"
          aria-label="Andamento"
          :value="tempo"
          @change="updateTempo"
        />BPM</label
      >
      <button
        class="sc-btn sc-btn--icon"
        aria-label="Voltar ao início"
        title="Voltar ao início"
        @click="move(0)"
        :disabled="!notes.length"
      >
        <SkipBack />
      </button>
      <button
        class="sc-btn sc-btn--filled"
        data-tour="play"
        :title="playing ? 'Pausar (Espaço)' : 'Reproduzir (Espaço)'"
        @click="togglePlayback"
        :disabled="!notes.length"
      >
        <component :is="playing ? Pause : Play" />{{ playing ? 'Pausar' : 'Reproduzir' }}
      </button>
    </div>
  </header>

  <main v-if="welcome" class="sc-workspace" :inert="modal">
    <WelcomeScreen
      :recent="recent"
      :busy="busy"
      :notice="notice || recoveryWarning"
      :error="failed"
      :invite="invite"
      @tour="startTour"
      @skip-tour="endTour"
      @dismiss="dismiss"
      @report="feedback = 'problem'"
      @create="load(true)"
      @open="load()"
      @search="gregobase = true"
      @example="load(true, true)"
      @recent="openRecent"
    />
    <GuidePanel v-if="guide" v-model="guide" @close="guide = undefined" />
  </main>
  <main v-else-if="editorOpen" class="sc-workspace" :inert="printing || modal">
    <aside v-if="inspecting" id="inspector" class="sc-panel"></aside>
    <Teleport v-else-if="view !== 2" :to="docked ? '#syllable-panel' : 'body'" :disabled="!docked">
      <aside v-if="!sidebar" class="sc-panel rail" aria-label="Painel lateral" data-tour="panel">
        <button
          class="sc-btn sc-btn--icon"
          aria-label="Abrir painel"
          title="Abrir painel"
          aria-expanded="false"
          @click="sidebar = true"
        >
          <PanelLeftOpen />
        </button>
        <hr />
        <button
          v-for="(icon, name) in sectionIcons"
          :key="name"
          class="sc-btn sc-btn--icon"
          :aria-label="String(name)"
          :title="String(name)"
          @click="showSection(String(name))"
        >
          <component :is="icon" />
        </button>
        <hr />
        <button
          class="sc-btn sc-btn--icon"
          aria-label="Neumas NABC"
          title="Neumas NABC"
          @click="showPanel('nabc')"
        >
          <Feather />
        </button>
        <button
          class="sc-btn sc-btn--icon"
          aria-label="Aparência"
          title="Aparência"
          @click="showPanel('style')"
        >
          <PaletteIcon />
        </button>
      </aside>
      <aside v-else class="sc-panel" aria-label="Painel lateral" data-tour="panel">
        <div class="sc-panel__head">
          <div class="sc-seg">
            <button :aria-pressed="panel === 'notes'" @click="panel = 'notes'">Paletas</button>
            <button
              :aria-pressed="panel === 'nabc'"
              title="Inserir neumas NABC"
              @click="panel = 'nabc'"
            >
              <span>NABC</span>
            </button>
            <button :aria-pressed="panel === 'style'" @click="panel = 'style'">Aparência</button>
          </div>
          <button
            class="sc-btn sc-btn--icon"
            aria-label="Recolher painel"
            title="Recolher painel"
            aria-expanded="true"
            @click="sidebar = false"
          >
            <PanelLeftClose />
          </button>
        </div>
        <div ref="paletteScroll" class="scroll" v-show="panel==='notes'">
          <Palette
            v-model:open="paletteOpen"
            :note="editable ? activeNote : undefined"
            :tool="tool"
            :can-insert="editable && !!score && engraving.notes"
            @drag="dragFromPalette"
            @drop-end="finishDrop"
            @tool="chooseTool"
            @edit="apply"
          />
        </div>
        <NabcTools v-if="panel==='nabc' && score" :score="score" :engraving="engraving" :tool="nabcTool"
          :group="lockedGroup ?? currentGroup" :selected="selected" :disabled="!editable" @choose="chooseNabc" @insert="insertNabc"/>
        <div class="scroll" v-if="panel==='style'">
          <EngravingPanel
            v-model="engraving"
            :score="score ?? undefined"
            :busy="!editable"
            @heading="changeHeading"
            @data="metadata = 'data'"
          >
            <PresetPicker
              label="Estilo"
              :style="engraving"
              :presets="presets"
              @choose="styles.choose($event)"
              @save="styles.savePreset($event, engraving)"
            />
            <label class="own">
              <span
                >Guardar este estilo nesta partitura<small>{{
                  own
                    ? 'Os ajustes valem só para ela e vão no arquivo.'
                    : 'Sem marcar, os ajustes valem para todas.'
                }}</small></span
              >
              <input
                type="checkbox"
                :checked="own"
                :disabled="!editable"
                @change="styles.keepInScore(($event.target as HTMLInputElement).checked)"
              />
            </label>
          </EngravingPanel>
        </div>
      </aside>
    </Teleport>
    <div class="editor">
      <Teleport v-if="view !== 2 && !inspecting" :to="docked ? '#syllable-strip' : 'body'" :disabled="!docked">
        <div class="context-strip">
          <template v-if="keyboardEntry">
            <span class="guidance"
              >Digite posições GABC ({{ positions.slice(0, 2 * score.lines + 5) }}) para inserir depois
              da nota selecionada · Esc para sair</span
            >
            <select
              v-model="keyboardShape"
              class="sc-select"
              aria-label="Forma da entrada por teclado"
              @change="($event.target as HTMLElement).blur()"
            >
              <option v-for="(label, id) in simpleShapes" :key="id" :value="id">{{ label }}</option>
            </select>
          </template>
          <template v-else-if="range">
            <strong>{{ range.first + 1 }}–{{ range.last + 1 }} · {{ count }} nota(s)</strong>
            <button class="sc-btn" title="Copiar (Ctrl+C)" @click="selectionAction('copy')">
              Copiar
            </button>
            <button class="sc-btn" title="Recortar (Ctrl+X)" @click="selectionAction('cut')">
              Recortar
            </button>
            <button
              class="sc-btn"
              :title="pasteTitle"
              :disabled="!copied"
              @click="selectionAction('paste')"
            >
              Colar
            </button>
            <button class="sc-btn" title="Duplicar (Ctrl+D)" @click="selectionAction('duplicate')">
              Duplicar
            </button>
            <button
              class="sc-btn sc-btn--icon"
              aria-label="Transpor para cima"
              title="Transpor para cima (↑)"
              @click="selectionAction('transpose', 1)"
            >
              <ArrowUp />
            </button>
            <button
              class="sc-btn sc-btn--icon"
              aria-label="Transpor para baixo"
              title="Transpor para baixo (↓)"
              @click="selectionAction('transpose', -1)"
            >
              <ArrowDown />
            </button>
            <button
              class="sc-btn sc-btn--icon sc-btn--danger"
              aria-label="Excluir seleção"
              title="Excluir seleção (Delete)"
              @click="selectionAction('delete')"
            >
              <Trash2 />
            </button>
            <button
              class="sc-btn sc-btn--icon"
              aria-label="Limpar seleção"
              title="Limpar seleção (Esc)"
              @click="move(selected)"
            >
              <X />
            </button>
          </template>
          <form v-else-if="blank && !docked && !tool && !nabcTool" class="starter" @submit.prevent="createSyllables">
            <label for="starter">Comece pela letra</label>
            <input
              id="starter"
              v-model="starter"
              class="sc-input sc-serif"
              placeholder="Ky-ri-e e-le-i-son"
              autocomplete="off"
            />
            <button class="sc-btn sc-btn--elevated" :disabled="!editable || !starter.trim()">
              Criar sílabas
            </button>
          </form>
          <template v-else>
            <span class="guidance" aria-live="polite">{{ guidance }}</span>
            <button
              v-if="copied && !tool && !nabcTool"
              class="sc-btn"
              :disabled="!editable"
              :title="pasteTitle"
              @click="selectionAction('paste')"
            >
              <ClipboardPaste />Colar
            </button>
            <button
              v-if="tool || nabcTool"
              class="sc-btn sc-btn--tonal"
              title="Voltar à seleção (Esc)"
              @click="chooseTool()"
            >
              <MousePointer2 />Inserindo {{ tool ? tools[tool] : 'NABC ' + nabcTool?.code }}
            </button>
          </template>
        </div>
      </Teleport>
      <div class="panes">
        <div v-if="view !== 2" class="canvas">
          <div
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
              @error="fail"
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
              title-hint
              @title="metadata = 'title'"
              @above="editAbove"
              @translation="translate"
              @comment="editComment"
            />
            <p v-else-if="editable" class="muted">Nenhuma peça para exibir. Abra uma partitura.</p>
          </div>
          <div class="readout">
            <button
              v-if="issues.length"
              class="nabc-issue"
              :disabled="!editable"
              :title="
                'Revisar campo NABC sem desenho · ' + issues[issueIndex]?.codes.join(', ')
              "
              @click="reviewNabc"
            >
              {{ issues.length }}
              {{ issues.length === 1 ? 'campo sem desenho' : 'campos sem desenho' }}
            </button>
            <span
              v-if="(score?.nabcLines ?? 0) > 2"
              title="Só as duas primeiras camadas são desenhadas. As demais são preservadas."
              >NABC · 2 de {{ score.nabcLines }}</span
            >
            <span
              v-else-if="score?.nabc && dirty"
              title="Use a aba NABC para inserir ou clique no neuma para editar."
              >Revisar NABC</span
            >
            <span v-if="tool && hover" class="position">{{ tools[tool] }} · {{ destination }}</span>
            <span v-else-if="noteHint" class="position">{{ noteHint }}</span>
            <span
              v-else-if="note && !range"
              class="position"
              :title="'Nota ' + (selected + 1) + ' de ' + notes.length"
              >{{ pitchNames[note.pitch ?? ''] || note.position }} · {{ note.shape }}</span
            >
          </div>
          <div class="sc-zoom">
            <button aria-label="Ajustar à largura" title="Ajustar à largura" @click="fit">
              <Scan />
            </button>
            <button aria-label="Diminuir zoom" title="Diminuir zoom" @click="magnify(zoom - 10)">
              <Minus />
            </button>
            <button aria-label="Aumentar zoom" title="Aumentar zoom" @click="magnify(zoom + 10)">
              <Plus />
            </button>
            <button title="Restaurar zoom (Ctrl+0)" @click="magnify(100)">{{ zoom }}%</button>
          </div>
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
        <GuidePanel v-if="guide" v-model="guide" @close="guide = undefined" />
      </div>
      <NoticeToast
        v-if="notice && !context"
        :message="notice"
        :error="failed"
        @close="dismiss"
        @report="feedback = 'problem'"
      />
      <div v-else-if="recoveryWarning" role="status" class="notice sc-toast">{{ recoveryWarning }}</div>
    </div>
  </main>

  <HelpDialog v-if="help" @close="help = false" @tutorial="openTutorial" />
  <AboutDialog v-if="about" @close="about = false" />
  <FeedbackDialog
    v-if="feedback"
    :kind="feedback"
    :score="!welcome && !!score"
    :last-error="lastError"
    @close="feedback = undefined"
  />
  <p class="sr-only" aria-live="polite">{{ announcement }}</p>

  <GregoBaseSearch
    v-if="gregobase"
    :busy="busy"
    :notice="notice"
    @open="chooseChant"
    @close="gregobase = false"
  />

  <SyllableWindow
    v-if="lockedGroup !== undefined && score?.groups[lockedGroup]"
    ref="syllable"
    v-model:zoom="syllableZoom"
    :inert="dialog"
    :score="score"
    :group="lockedGroup"
    :engraving="engraving"
    :selected="selected"
    :selected-bar="selectedBar?.symbol"
    :range="range"
    :anchor="anchor"
    :highlight="highlight"
    :tool="tool"
    :nabc-tool="nabcTool"
    :erasing="erasing"
    :palette-drag="paletteDrag"
    :editing-lyric="inlineTarget === lockedGroup"
    :busy="busy"
    :can-undo="canUndo && editable"
    :can-redo="canRedo && editable"
    :playing="playing"
    :hint="tool && hover ? tools[tool] + ' · ' + destination : noteHint"
    :notice="notice"
    :failed="failed"
    @dismiss="dismiss"
    :preview-step="editable && !inline && !context ? previewStep : undefined"
    @insert="place"
    @insert-nabc="insertNabc"
    @nabc="operate"
    @bar="selectBar"
    @context="openMenu"
    @lyric="editInline"
    @comment="editComment"
    @above="editAbove"
    @translation="translate"
    @span="span"
    @drop-action="onNote"
    @hover="hover = $event"
    @hint="noteHint = $event"
    @error="fail"
    @cancel="chooseTool()"
    @erase="erase"
    @select="move"
    @shift="shiftNote"
    @history="undo"
    @play="togglePlayback"
    @close="closeSyllable"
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
    @above="editAbove"
    @comment="editComment"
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
  <div
    v-if="removing"
    class="overlay sc-backdrop"
    @pointerdown.self="removing = undefined"
  >
    <section
      class="sc-dialog"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="remove-title"
      @keydown.tab.prevent="cycleConfirm"
    >
      <h2 id="remove-title" class="sc-dialog__title">
        {{ removing === 'cut' ? 'Recortar' : 'Excluir' }} {{ count }} nota(s)?
      </h2>
      <p class="sc-dialog__body sc-serif affected">
        {{ affected.map((g) => g.lyric || '∅').join(' · ') }}
      </p>
      <p class="sc-dialog__body">
        A letra, os sinais de pauta e
        {{ affected.reduce((n, g) => n + g.comments.length, 0) }} comentário(s) ficam no lugar.
      </p>
      <p v-if="affected.some((g) => g.nabc)" class="sc-note">
        Confira o alinhamento da transcrição NABC preservada.
      </p>
      <div class="sc-dialog__actions">
        <button
          ref="cancelRemove"
          class="sc-btn sc-btn--elevated"
          @click="removing = undefined"
        >
          Cancelar</button
        ><button ref="approveRemove" class="sc-btn sc-btn--filled" @click="confirmRemove">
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
.starter {
  display: flex;
  align-items: center;
  flex: 1;
  gap: 10px;
}
.starter .sc-input {
  flex: 1;
  max-width: 420px;
  height: 30px;
  padding-block: 0;
}
.own {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin: 4px 0 8px;
}
.own small {
  display: block;
}
.affected {
  max-height: 28vh;
  overflow: auto;
}
</style>
