<script setup lang="ts">
import { vDialog } from './dialog'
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
  type Component,
} from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Library, LayoutGrid,
  BookImage,
  ClipboardPaste,
  CodeXml,
  Columns2,
  Download,
  Palette as PaletteIcon,
  PanelLeftClose,
  PanelLeftOpen,
  Eraser,
  Hand,
  Keyboard,
  Minus,
  MousePointer2,
  Pause,
  Play,
  Piano,
  Plus,
  Redo2,
  Scan,
  ScanSearch,
  SkipBack,
  Trash2,
  Undo2,
  X,
  Search,
  ZoomIn,
} from '@lucide/vue'
import {
  AboveIcon,
  InsertIcon,
  LyricIcon,
  ModernIcon,
  NoteDownIcon,
  NoteUpIcon,
  PorrectusIcon,
  ScoreIcon,
  TextIcon,
} from './scoreIcons'
import { sessionViews, writeSession } from './lastSession'
import { preparePan, useTrackpad, viewGesture, zoomCentre, type ViewTool } from './viewTools'
import GabcEditor from './GabcEditor.vue'
import ProjectPanel from './ProjectPanel.vue'
import MetadataEditor from './MetadataEditor.vue'
import AnnotationEditor from './AnnotationEditor.vue'
import AbovePopover from './AbovePopover.vue'
import {
  invalidSign,
  placeSyllables,
  slots,
  translationChanges,
  written as writtenTranslation,
} from './translation'
import { aboveOfNote, complexAbove, withAbove } from './above'
import { annotationText, lyricAnnotations } from './annotations'
import InkFields from './InkFields.vue'
import { pointsPerMm, readInk, type Ink } from './ink'
import { bareLyric, inkKind, inkOf, inkOperations, withLyric, type InkKind } from './textInk'
import { eraseKey, erasure, readEraseKey, type EraseTarget } from './eraser'
import type { HeaderChange } from './headings'
import type { LyricChange } from './lyrics'
import { setSection } from './panelSections'
import CommentEditor from './CommentEditor.vue'
import CleanDialog from './CleanDialog.vue'
import { cleans, type Clean } from './clean'
import TextMenu from './TextMenu.vue'
import { initialLetter, withInitialLetter } from './initial'
import type { SheetTextTarget } from './textStyles'
import type { Engraving } from './engraving'
import PresetPicker from './PresetPicker.vue'
import TourGuide from './TourGuide.vue'
import { markTour, tourSeen } from './tour'
import { useStyles } from './useStyles'
import { sectionIcons } from './paletteSections'
import SettingsDialog, { type SettingsSection } from './SettingsDialog.vue'
import { changeInterfaceProfile, clampChordVolume, clampTempo, readPreferences, needsInitialSetup, enhancedPlaybackReady, rhythmicInterpretationReady, type Preferences, type InterfaceProfile, startViews, symbolDot, breakSide, staffLetters } from './preferences'
import { readShortcuts, shortcutChord, findShortcut, type Shortcuts } from './shortcuts'
import InlineLyric from './InlineLyric.vue'
import { styleHeader, styleText } from './presets'
import ScoreMenu from './ScoreMenu.vue'
import NabcEdit from './NabcEdit.vue'
import NoteDialog from './NoteDialog.vue'
import SplitDialog from './SplitDialog.vue'
import { attachments, liquescences } from './summary'
import { resetMemory } from './memory'
import { pixelBases } from './layout'
import { t as localize, t } from './i18n'
import NeumesDialog from './NeumesDialog.vue'
import PrintPreview from './PrintPreview.vue'
import BookletPanel from './BookletPanel.vue'
import ImagePreview from './ImagePreview.vue'
import FolioWorkspace from './FolioWorkspace.vue'
import SplitHandle from './SplitHandle.vue'
import { useFolio } from './useFolio'
import { bookletImage, type BookletBlock, type BookletTool } from './booklet'
import ModernBar from './ModernBar.vue'
import MaestroPanel from './MaestroPanel.vue'
import { maestroColors, noteAnchor, drawingPath, type MaestroTool, type MaestroDraft, type Point } from './maestro'
import ModernPages from './ModernPages.vue'
import {
  clampTranspose,
  clefOffset,
  firstNoteOptions,
  openingClef,
  readModern,
  saveModern,
  transposeLabel,
  type ModernOptions,
} from './modern'
import Sheet from './Sheet.vue'
import {
  consecutive,
  groupOf,
  noteKey,
  pickedNotes,
  withoutAttached,
  type PickMode,
} from './selection'
import { pitchedSigns, shapeLabels } from './summary'
import { nabcIssues, tradition, type NabcTool } from './nabc'
import NabcTools from './NabcTools.vue'
import type { NabcInsertion } from './nabcInsertion'
import Palette from './Palette.vue'
import TextPanel from './TextPanel.vue'
import { lyricDraft, lyricFields, withChanges, writtenLyrics } from './lyrics'
import EngravingPanel from './EngravingPanel.vue'
import {
  type Group,
  hasChords,
  pitchNames,
  untitled,
  plainText,
  simpleShapes,
  type Action,
  type Tool,
  tools,
  signs,
  groupControls,
  clefSign,
  validClefLine,
  type Score,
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
import FirstRun from './FirstRun.vue'
import HelpDialog from './HelpDialog.vue'
import AboutDialog from './AboutDialog.vue'
import UpdateDialog from './UpdateDialog.vue'
import GitDialog from './GitDialog.vue'
import { useUpdates } from './useUpdates'
import FeedbackDialog from './FeedbackDialog.vue'
import NoticeToast from './NoticeToast.vue'
import type { FeedbackKind } from './feedback'
import type { Guide } from './GuidePanel.vue'
import MenuBar from './MenuBar.vue'
import CommandPalette from './CommandPalette.vue'
import { indexActions, runAction, type Menu } from './actions'
import ContextToolbar from './ContextToolbar.vue'
import { appearanceCommands, paletteCommands, resolveToolbar, type ToolbarTabId } from './toolbar'
import { applyTheme, readTheme, themes, type Theme } from './theme'

const preferences = ref(readPreferences())
const firstRunPending = ref(needsInitialSetup())
const updateDialog = ref(false)
const gitDialog = ref(false)
const {
  result: updateResult, available: availableUpdate, checking: checkingUpdates, failed: updateFailed,
  openFailed: updateOpenFailed, opening: updateOpening, showBanner: showUpdateBanner,
  check: checkUpdates, open: openUpdateLink, dismissBanner: dismissUpdateBanner,
} = useUpdates(computed(() => preferences.value.checkUpdates && !firstRunPending.value))
function openUpdates() {
  updateDialog.value = true
  void checkUpdates()
}
const toolbarTab = ref<ToolbarTabId>('home')
const tourToolbar = ref(false)
const tourTab = ref<ToolbarTabId>()
function chooseProfile(profile: InterfaceProfile) {
  preferences.value = changeInterfaceProfile(preferences.value, profile)
}
function collapseToolbar(collapsed: boolean) {
  preferences.value = { ...preferences.value, toolbarCollapsed: collapsed }
}
function chooseToolbarTab(tab: ToolbarTabId) {
  toolbarTab.value = tab
  if (preferences.value.toolbarCollapsed) collapseToolbar(false)
}
const view = ref(Object.keys(startViews).indexOf(preferences.value.view))
const codeVisible = computed(() => view.value === 1 || view.value === 2)
// Na entrada por teclado o código também fica carregado, mesmo com só a pauta à vista.
const keyboardEntry = ref(false)
const codeLoaded = computed(() => codeVisible.value || keyboardEntry.value)
const starter = ref('')
const starterDraft = computed(() => !!starter.value.trim())
const {
  code,
  recovery,
  recoveryWarning,
  restoreRecovery,
  acceptRecoveryDraft,
  discardRecovery,
  name,
  format,
  savedPath,
  autoSaving,
  autoSaved,
  autoSaveBlocked,
  restoredSession,
  dirty,
  notice,
  failed,
  lastError,
  pages,
  project, projectChange, projectAdd, projectBlank, exportCollection, maestro, maestroChange, booklet, saveBooklet, folio, saveFolio, chantIds,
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
  starting,
  save: write,
  recent,
  openRecent,
  refreshRecent,
  incoming,
  openIncoming,
  openDroppedCopy,
  opened,
  imported,
  scanning,
  exportScore,
  exportLatex,
  exportCompatible,
  previewStep,
  edit,
  insert,
  setLyrics,
  setChord,
  changeAll,
  setMetadata,
  eraseElements,
  select,
  undo: history,
  notify,
  fail,
  dismiss,
} = useDocument(codeLoaded, preferences.value.start, {
  unsaved: () => starterDraft.value || lyricsChanged.value || translationChanged.value,
  save: async () => {
    if (!(await save())) return false
    if (translationChanged.value)
      fail('A partitura foi salva, mas sobraram sílabas da tradução que não couberam na letra.')
    return !translationChanged.value
  },
})
const bookletOpen = ref(false)
const bookletTool = ref<BookletTool>()
const bookletBefore = ref<number>()
const bookletSelected = ref<number>()
const bookletGaps = shallowRef<number[]>([])
const bookletMissing = ref(false)
const bookletPreparing = ref(false)
const bookletPanel = ref<InstanceType<typeof BookletPanel>>()
const currentBooklet = computed(()=>booklet.value[piece.value]??{blocks:[],active:true})
const activeBooklet = computed(()=>currentBooklet.value.active?currentBooklet.value.blocks:[])
const maestroOpen = ref(false)
const maestroTool = ref<MaestroTool>()
const maestroDrawing = ref(false)
const maestroColor = ref(maestroColors[0])
const maestroText = ref('')
const maestroVisible = ref(true)
const maestroOutput = ref(false)
const currentMaestro = computed(()=>maestro.value[piece.value]??[])
const activeMaestro = computed(()=>currentMaestro.value.filter(m=>m.active).map(m=>m.draft))
const { pending, applying } = code
const sourceEditor = ref<InstanceType<typeof GabcEditor>>()
const entryEditor = ref<InstanceType<typeof GabcEditor>>()
const codeEditor = computed(() => sourceEditor.value ?? entryEditor.value)
const modernOptions = ref(readModern())
const initialClef = computed(() => openingClef(score.value))
const startsInF = computed(() => initialClef.value.key === 'f')
let preferredClef = modernOptions.value.modern
// A clave automática de fá não substitui a preferência das demais peças.
watch([piece, opened, startsInF], () => {
  const modern = startsInF.value ? 'bass' : preferredClef
  if (modern !== modernOptions.value.modern) modernOptions.value = { ...modernOptions.value, modern }
})
function changeModern(options: ModernOptions) {
  modernOptions.value = options
  if (!startsInF.value) preferredClef = options.modern
  saveModern({ ...options, modern: preferredClef })
}
const firstNotes = computed(() =>
  firstNoteOptions(notes.value[0], initialClef.value, modernOptions.value.modern),
)
function setTranspose(value: number) {
  modernOptions.value = { ...modernOptions.value, transpose: clampTranspose(value) }
}
const { playing, tempo, toggle, stop, audition, canPlayChords } = usePlayback(
  notes,
  () => score.value?.groups ?? [],
  selected,
  computed(() => modernOptions.value.transpose + clefOffset(modernOptions.value.modern)),
  preferences.value.tempo,
  () => rhythmicInterpretationReady && preferences.value.rhythm,
  () => preferences.value.playChords,
  () => preferences.value.chordVolume / 100,
)
const recording = useSession(score, notice)
const views: { label: string; icon: Component; hint?: string; keywords?: string }[] = [
  { label: 'Partitura', icon: ScoreIcon },
  { label: 'Dividido', icon: Columns2 },
  { label: 'Código', icon: CodeXml },
  { label: 'Inspecionar', icon: ScanSearch },
  { label: 'Texto', icon: TextIcon, hint: 'Texto: a letra, a tradução e o título' },
  {
    label: 'Moderna',
    icon: ModernIcon,
    hint: 'Moderna: a peça em clave de sol ou de fá, para ver e imprimir',
    keywords: 'notação moderna pauta de cinco linhas clave de sol fá transpor tom órgão',
  },
]
/** A barra leva as vistas de todo dia. O código sozinho e a inspeção ficam só no menu Exibir. */
const viewTabs = [0, 1, 4, 5].map((i) => [i, views[i]] as const)
const viewMenu = [0, 1, 4, 5, 2, 3].map((i) => [i, views[i]] as const)
const inspecting = computed(() => view.value === 3)
/** A letra, a tradução e o título ao lado da pauta, no lugar do painel lateral. */
const texting = computed(() => view.value === 4)
/** A peça transcrita para a pauta moderna. Nela nada se edita. */
const modern = computed(() => view.value === 5)
const modernPages = ref<InstanceType<typeof ModernPages>>()
const textPanel = ref<InstanceType<typeof TextPanel>>()
// Recolhido, o painel lateral continua visível como uma faixa de ícones.
const sidebar = computed({
  get: () => preferences.value.sidebar,
  set: (sidebar) => (preferences.value = { ...preferences.value, sidebar }),
})
provide(staffLetters, computed(()=>preferences.value.staffLetters))
provide(
  breakSide,
  computed(() => preferences.value.breakSide),
)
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
const panel = ref<'project' | 'notes' | 'nabc' | 'style'>('notes')
// Ao abrir um projeto, os cantos aparecem primeiro.
watch(() => !!project.value, (open) => (panel.value = open ? 'project' : panel.value === 'project' ? 'notes' : panel.value))
/** Na aba NABC: a transcrição do neuma escolhido, no lugar do catálogo para inserir. */
const nabcEditing = ref(false)
const nabcTool = ref<NabcTool>()
const paletteOpen = ref(Object.keys(sectionIcons).filter((name) => name !== 'Marcas da nota'))
const paletteScroll = ref<HTMLElement>()
const palettePanel = ref<InstanceType<typeof Palette>>()
const appearanceScroll = ref<HTMLElement>()
async function showSection(name: string) {
  showPanel('notes')
  if (!paletteOpen.value.includes(name)) paletteOpen.value = [...paletteOpen.value, name]
  await nextTick()
  palettePanel.value?.showSection(name)
  await nextTick()
  paletteScroll.value
    ?.querySelector('[data-section="' + name + '"]')
    ?.scrollIntoView({ block: 'start' })
}
const tool = ref<Tool>()
/** A última forma usada volta com o botão Inserir. */
const lastTool = ref<Tool>('punctum')
const viewTool = ref<ViewTool>()
const erasing = ref(false)
/** Cada clique na folha escolhe onde escrever acima da pauta. */
const writing = ref(false)
const reference = ref(false)
/** Depois de aberta, a referência só se esconde: o arquivo escolhido e o lugar nele continuam. */
const referenceUsed = ref(false)
watch(reference, (shown) => shown && (referenceUsed.value = true))
watch(imported, (source) => {
  reference.value = !!source
  if (source) {
    view.value = 0
    guide.value = undefined
    leaveKeyboard()
    chooseTool()
  }
})
/** Deixa a peça, depois de oferecer salvar, e mostra a tela inicial. */
async function goHome() {
  if (welcome.value || busy.value) return
  const before = opened.value
  // Uma partitura vazia toma o lugar da peça, para nada dela ficar pendente.
  await load('new')
  if (opened.value === before) return
  chooseTool()
  leaveKeyboard()
  closeMenu()
  reference.value = false
  guide.value = undefined
  welcome.value = true
}
const lockedGroup = ref<number>()
const syllable = ref<InstanceType<typeof SyllableWindow>>()
const syllableZoom = ref(300)
// As ferramentas só mudam de lugar depois que a janela da sílaba existe.
// O destino do Teleport muda junto, porque o Vue só o procura de novo nesse caso.
const docked = computed(() => lockedGroup.value !== undefined && !!syllable.value)
const gregobase = ref(false)
const creating = ref(false)
const creationDialog = ref<HTMLElement>()
function newScore() {
  if (busy.value) return
  addingTo.value = undefined
  creating.value = true
  void nextTick(() => creationDialog.value?.focus())
}
function startScore(action: string) {
  creating.value = false
  if (action === 'blank') void blankScore()
  else invokeAction(action)
}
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
// A entrada por teclado escreve no próprio código GABC, enquanto a pauta continua à vista.
const leaving = ref(false)
let written = 0
function toggleKeyboard() {
  if (keyboardEntry.value) return leaveKeyboard()
  if (!editable.value) return
  chooseTool()
  written = notes.value.length
  keyboardEntry.value = true
}
/** Aplica o que falta antes de guardar o código. Um erro mantém a faixa aberta. */
function leaveKeyboard() {
  if (!keyboardEntry.value) return
  leaving.value = pending.value && !codeVisible.value
  if (leaving.value) void code.apply().then(settle)
  else keyboardEntry.value = false
}
function settle() {
  if (!leaving.value || (pending.value && !code.error.value)) return
  leaving.value = false
  if (pending.value) notify('Corrija o GABC ou use Reverter para sair da entrada por teclado.')
  else keyboardEntry.value = false
}
watch([pending, code.error], settle)
watch([piece, view, opened], () => {
  leaving.value = keyboardEntry.value = false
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
// Salvar grava no arquivo aberto; "Salvar como" escolhe outro destino ou formato.
// Devolve true só quando o arquivo foi gravado. Quando não dá, sempre diz por quê.
const saving = ref(false)
async function save(target = format.value, choose = false) {
  if (saving.value || (busy.value && !applying.value)) return false
  saving.value = true
  try {
    if (!(await prepareOutput('Não foi salvo'))) return false
    if (project.value && target === 'gabc') return !!(await exportCollection())
    return !!(await write(target, choose))
  } finally {
    saving.value = false
  }
}
async function prepareOutput(consequence: string, exporting = false) {
  if (!(await applyCode(consequence))) return false
  if (starterDraft.value && !(await createSyllables())) return false
  if (!(await applyTexts())) return false
  if (!(await folioFiles.flush())) return false
  if (exporting && translationChanged.value) {
    view.value = 4
    fail('Conclua a tradução antes de exportar.')
    return false
  }
  await styles.flush()
  return true
}
async function exportCurrent(extension: 'svg' | 'png' | 'latex') {
  if (!(await prepareOutput('Não foi exportado', true))) return
  if (extension === 'latex') {
    if (maestroOutput.value && activeMaestro.value.length) return fail(localize('As marcações não podem ser incluídas em LaTeX. Use PDF, SVG ou PNG.'))
    await exportLatex(engraving.value)
  } else await exportScore(extension, engraving.value, maestroOutput.value?activeMaestro.value:[])
}
function idle() {
  if (!busy.value) return
  return new Promise<void>((resolve) => watch(busy, () => resolve(), { once: true }))
}
const blocked = ref('')
/** Aplica o rascunho GABC. Se ele tem um erro, avisa. */
async function applyCode(consequence: string) {
  await idle()
  while (pending.value && code.ready.value && !code.error.value) {
    await code.apply()
    await idle()
  }
  if (!pending.value) return true
  blocked.value =
    consequence + ': corrija o GABC ou use Reverter. ' + (code.error.value || 'O código não foi lido.')
  fail(blocked.value)
  return false
}
watch(pending, (draft) => {
  if (!draft && blocked.value && notice.value === blocked.value) dismiss()
})
function chooseNabc(chosen?: NabcTool) {
  chooseTool()
  if (chosen) {
    leaveKeyboard()
    noteChosen.value = false
    nabcTool.value = chosen
  }
}
async function insertNabc(op: NabcInsertion, index?: number) {
  if (!editable.value || !nabcTool.value) return
  stop()
  if (await change(op) && index !== undefined) select(index)
}
watch(panel, () => {
  if (panel.value === 'nabc' || nabcTool.value) chooseTool(undefined, true)
})
/**
 * Alguém escolheu a nota selecionada. Ao abrir a peça, inserir ou usar Esc há sempre uma nota em
 * vista, mas ninguém a escolheu: aí a paleta insere em vez de mudar a forma dela.
 */
const noteChosen = ref(false)
// O cursor de navegação permanece quando se clica no vazio, mas deixa de ser alvo de edição.
const selectionCleared = ref(false)
function chooseTool(shape?: Tool, keepRange = false, fromMaestro = false) {
  closeBooklet()
  if (!fromMaestro) maestroTool.value = undefined
  nabcTool.value = undefined
  viewTool.value = undefined
  erasing.value = writing.value = false
  if (shape) {
    leaveKeyboard()
    noteChosen.value = false
    lastTool.value = shape
  }
  stop()
  if (!keepRange) anchor.value = picked.value = undefined
  tool.value = shape
}
/** O que um clique na folha faz agora. A barra, a faixa e a moldura mostram o mesmo modo. */
const mode = computed(() => {
  if (bookletTool.value) return 'booklet'
  if (tool.value || nabcTool.value) return 'insert'
  if (erasing.value) return 'erase'
  if (writing.value) return 'above'
  return viewTool.value ?? 'select'
})
const modeLabel = computed(
  () =>
    ({
      select: '',
      booklet: localize(bookletTool.value==='image'?'Adicionar imagem':'Adicionar texto'),
      insert: 'Inserindo ' + (tool.value ? tools[tool.value] : 'NABC ' + nabcTool.value?.code),
      erase: 'Borracha',
      above: 'Texto acima da pauta',
      hand: 'Mão',
      zoom: 'Zoom',
    })[mode.value],
)
const modeIcons = {
  booklet: BookImage,
  select: MousePointer2,
  insert: InsertIcon,
  erase: Eraser,
  above: AboveIcon,
  hand: Hand,
  zoom: ZoomIn,
}
function chooseMode(next: Exclude<keyof typeof modeIcons,'booklet'>) {
  noteChosen.value = false
  if (next === 'erase') return toggleEraser()
  chooseTool(next === 'insert' ? lastTool.value : undefined)
  leaveKeyboard()
  if (next === 'above') writing.value = true
  if (next === 'hand' || next === 'zoom') viewTool.value = next
}
function missed() {
  notify('Modo de inserção: clique sobre a pauta para inserir, ou pressione Esc para selecionar.')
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
const folioFiles = useFolio({
  folio, scores: pages, booklet, engraving, name, opened, busy, save: saveFolio, ids: chantIds,
})
async function openFile(file: string) {
  if (!(await prepareOutput('O arquivo não foi aberto'))) return
  if (!editable.value || !project.value) return
  stop()
  if (view.value === 0 || view.value > 2) view.value = 1
  await folioFiles.open(file)
}
const folioWorkspace = ref<InstanceType<typeof FolioWorkspace>>()
// No máximo três colunas: uma à esquerda, o centro e uma à direita.
const leftTaken = computed(
  () => !folioFiles.file.value && (texting.value || bookletOpen.value || maestroOpen.value || inspecting.value),
)
const paletteShown = computed(
  () => !folioFiles.file.value && !leftTaken.value && view.value !== 2 && !modern.value,
)
// A direita é uma só: ajuda, referência ou código. Na vista Código, ele é o centro.
const codeShown = computed(
  () => codeVisible.value && !!score.value && (view.value === 2 || (!reference.value && !guide.value)),
)
// Imagem do folheto vista no centro; some se for excluída ou o projeto fechar.
const pickedImage = ref<string>()
const shownImage = computed(() =>
  project.value && pickedImage.value && folioFiles.assets.value[pickedImage.value] ? pickedImage.value : undefined,
)
// Abrir um arquivo, outro canto ou outra vista fecha a imagem.
watch([() => folioFiles.file.value, piece, view], () => (pickedImage.value = undefined))
const projectProps = computed(() => ({
  groups: project.value!,
  scores: pages.value,
  piece: piece.value,
  disabled: !editable.value || lyricsChanged.value || translationChanged.value,
  assets: folioFiles.assets.value,
  shown: shownImage.value,
  file: folioFiles.file.value,
}))
const projectEvents = {
  change: projectChange,
  select: (index: number) => {
    pickedImage.value = undefined
    folioFiles.close()
    switchPiece(index)
  },
  addChant: startAdding,
  export: () => save('gabc', true),
  print: openPrint,
  open: (file: string) => {
    pickedImage.value = undefined
    return openFile(file)
  },
  showImage: (name: string) => (pickedImage.value = pickedImage.value === name ? undefined : name),
  addImage: folioFiles.addImage,
  removeImage: folioFiles.removeImage,
  insert: (index: number) => folioWorkspace.value?.insertChant(index),
  insertImage: (name: string) => folioWorkspace.value?.insertImage(name),
}
const printIndices=ref<number[]>()
/** 'title' abre para dar ou corrigir o título; 'data', para os demais dados. */
const metadata = ref<'title' | 'data'>()
/** Quem parte do título na folha quer vê-lo nela. O modo não depende disso. */
function editHeading(role?: SheetTextTarget['role']) {
  metadata.value = role === 'mode' ? 'data' : 'title'
}
const annotationGroup = ref<number>()
const aboveTarget = ref<{ group: number; note?: number; chord?: boolean; x: number; y: number }>()
const lastAbove = ref<Ink>({})
const commentGroup = ref<number>()
const neumesOpen = ref(false)
const cleaning = ref(false)
/** Janela dos ajustes raros da nota atual. */
const adjusting = ref(false)
const figureRequest = ref(0)
const openFigures = ref(false)
const splitGroup = ref<number>()
const tour = ref(false)
const invite = ref(!tourSeen())
const settings = ref<SettingsSection>()
const firstRunVisible = computed(() => firstRunPending.value && !busy.value && !scanning.value && !recovery.value)
function finishFirstRun(value: Preferences) {
  preferences.value = { ...value }
  view.value = Object.keys(startViews).indexOf(value.view)
  // Um documento recebido ao abrir o aplicativo não é substituído pela escolha.
  if (welcome.value && value.start === 'blank') welcome.value = false
  firstRunPending.value = false
}
const shortcuts = ref(readShortcuts())
const dialog = computed(
  () =>
    firstRunPending.value ||
    !!scanning.value ||
    !!metadata.value ||
    commentGroup.value !== undefined ||
    neumesOpen.value ||
    cleaning.value ||
    (adjusting.value && !!activeNote.value) ||
    splitGroup.value !== undefined ||
    tour.value ||
    creating.value ||
    gregobase.value ||
    help.value ||
    about.value ||
    updateDialog.value ||
    gitDialog.value ||
    !!feedback.value ||
    annotationGroup.value !== undefined ||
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
/** Depois de oferecer salvar a partitura aberta, volta ao estado de fábrica. */
async function resetAll(chants: boolean) {
  if (!(await confirmDiscard())) return
  try {
    await resetMemory(chants)
  } catch (error) {
    fail('Não foi possível apagar a memória: ' + String(error))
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
// A primeira nota usa o ALT da sílaba, salvo se o arquivo já trouxer uma diretiva.
function aboveIndex(group: Group, index?: number) {
  const first = group.symbols.find((s) => s.kind === 'note')
  if (first?.kind === 'note' && first.index === index && !first.chord && !aboveOfNote(group, index))
    return undefined
  return index
}
/** Na vista moderna, a Mão captura os cliques para a área de trabalho. */
function editModernChord(event: MouseEvent) {
  const label = document.elementFromPoint(event.clientX, event.clientY)?.closest<SVGElement>('[data-chord]')
  if (!label) return
  const { chord, chordNote } = label.dataset
  editAbove(Number(chord), chordNote === undefined ? undefined : Number(chordNote), true)
}
function editAbove(group: number, note?: number, chord = false) {
  if (!editable.value || !score.value?.groups[group]) return
  closeMenu()
  closeInline()
  const point = syllable.value
    ? syllable.value.abovePoint(note)
    : sheet.value?.abovePoint(group, note)
  const { x, y } = point ?? { x: window.innerWidth / 2 - 170, y: 160 }
  aboveTarget.value = { group, note, chord, x, y }
}
const aboveSource = computed(() => {
  const { group, note } = aboveTarget.value ?? {}
  const target = group === undefined ? undefined : score.value?.groups[group]
  if (!target) return ''
  if (aboveTarget.value?.chord) {
    if (note === undefined) return target.chord?.text ?? ''
    const symbol = target.symbols.find((s) => s.kind === 'note' && s.index === note)
    return symbol?.kind === 'note' ? symbol.chord?.text ?? '' : ''
  }
  return note === undefined ? (target.chord?.rubric ?? lyricAnnotations(target.lyric).above) : aboveOfNote(target, note)
})
/** Os textos que a peça já usa, com a cor deles, e depois os mais comuns. */
const aboveSuggestions = computed(() => {
  if (aboveTarget.value?.chord) {
    const used = (score.value?.groups ?? []).flatMap((group) => [
      group.chord?.text,
      ...group.symbols.flatMap((s) => s.kind === 'note' ? s.chord?.text : undefined),
    ]).filter((text): text is string => !!text)
    return [...new Set([...used, 'C', 'Dm', 'G7', 'Am', 'F'])].slice(0, 8)
  }
  const used = (score.value?.groups ?? []).flatMap((group) => [
    group.chord?.rubric ?? lyricAnnotations(group.lyric).above,
    ...group.symbols.flatMap((s) => (s.kind === 'note' ? aboveOfNote(group, s.index) : '')),
  ])
  const found = new Map<string, string>()
  for (const source of [...used, 'Schola', 'Todos', 'Solo', 'Sacerdote', 'Cantor']) {
    const text = annotationText(source).trim()
    if (text && !found.has(text)) found.set(text, source)
  }
  return [...found.values()].slice(0, 8)
})
async function saveAbove(text: string) {
  if (!aboveTarget.value) return
  const { group, note, chord } = aboveTarget.value
  const { lyric, joined } = score.value.groups[group]
  if (chord) {
    const saved = note === undefined
      ? await setChord(group, text)
      : await change({ type: 'noteExtra', index: note, kind: 'chord', value: text })
    if (saved) aboveTarget.value = undefined
    return
  }
  const saved =
    note === undefined
      ? await setLyrics([{ group, lyric: withAbove(lyric, text, score.value.groups[group].chord?.prefix), joined }])
      : await change({
          type: 'noteExtra',
          index: note,
          kind: 'above',
          value: text && '[alt:' + text + ']',
        })
  if (!saved) return
  if (text) lastAbove.value = readInk(text)
  aboveTarget.value = undefined
}
// A letra e a tradução são escritas na vista Texto, e a folha já as mostra antes de gravadas.
/** Um texto que descreve a peça e o que foi escrito nele, até ser gravado. */
function pieceText(write: (groups: Group[]) => string) {
  const text = ref('')
  /** O texto que corresponde ao que está na peça. */
  const base = ref('')
  watch([score, opened, piece], ([now], [, ...last]) => {
    const same = opened.value === last[0] && piece.value === last[1]
    // O que está sendo escrito não se perde quando a peça muda por outro caminho.
    if (same && text.value !== base.value) return
    text.value = base.value = now ? write(now.groups) : ''
  })
  return { text, base, changed: computed(() => !!score.value && text.value !== base.value) }
}
const { text: lyrics, base: lyricsBase, changed: lyricsChanged } = pieceText(writtenLyrics)
const {
  text: translation,
  base: translationBase,
  changed: translationChanged,
} = pieceText(writtenTranslation)
const lyricsDraft = computed(() =>
  lyricsChanged.value ? lyricDraft(lyrics.value, score.value.groups) : undefined,
)
/** A peça com a letra escrita. A tradução se encaixa nesta letra. */
const lyricGroups = computed(() => {
  const draft = lyricsDraft.value
  if (!draft?.changes.length || draft.invalid) return score.value?.groups
  return withChanges(score.value.groups, draft.changes)
})
const translationDraft = computed(() =>
  translationChanged.value ? translationChanges(translation.value, lyricGroups.value) : [],
)
const shownScore = computed(() => {
  if (lyricGroups.value === score.value?.groups && !translationDraft.value.length) return score.value
  return { ...score.value, groups: withChanges(lyricGroups.value, translationDraft.value) }
})
const translationExcess = computed(() =>
  translationChanged.value ? placeSyllables(translation.value, slots(lyricGroups.value)).excess : 0,
)
/** Leva a letra para a peça. Com sílabas a mais nada é gravado: a última sairia da pauta. */
async function saveLyricText() {
  await idle()
  const text = lyrics.value
  const draft = lyricsDraft.value
  if (!draft) return true
  if (draft.invalid || draft.excess) return false
  if (draft.changes.length && !(await setLyrics(draft.changes))) return false
  if (lyrics.value === text) lyricsBase.value = text
  return true
}
/** Leva a tradução para a peça. O que não coube continua no campo. */
async function saveTranslation() {
  await idle()
  const text = translation.value
  if (!translationChanged.value) return true
  if (invalidSign(text)) return false
  // Com a letra ainda por corrigir, a tradução espera: os lugares dela podem mudar.
  if (lyricGroups.value !== score.value.groups) return false
  const changes = translationDraft.value
  if (changes.length && !(await setLyrics(changes))) return false
  if (!translationExcess.value && translation.value === text) translationBase.value = text
  return true
}
async function saveTexts() {
  if (await saveLyricText()) await saveTranslation()
}
async function applyTexts() {
  if (!(await saveLyricText())) {
    const draft = lyricsDraft.value
    if (!draft?.invalid && !draft?.excess) return false
    view.value = 4
    fail(
      draft.invalid
        ? 'Não foi salvo: retire o sinal ' + draft.invalid + ' da letra.'
        : 'Não foi salvo: a letra tem ' + draft.excess + ' sílaba(s) a mais que a pauta.',
    )
    return false
  }
  const sign = translationChanged.value ? invalidSign(translation.value) : undefined
  if (!sign) return saveTranslation()
  view.value = 4
  fail('Não foi salvo: retire o sinal ' + sign + ' da tradução.')
  return false
}
// Sair da vista Texto pelo teclado também grava.
watch(view, (_, old) => {
  if (old === 4) void saveTexts()
})
async function translate(group = currentGroup.value) {
  if (!editable.value || !score.value) return
  closeMenu()
  if (lockedGroup.value !== undefined) closeSyllable()
  leaveKeyboard()
  chooseTool()
  annotationGroup.value = undefined
  view.value = 4
  await nextTick()
  textPanel.value?.focusTranslation(group)
}
function followSyllable(group: number) {
  const first = score.value.groups[group]?.symbols.find((s) => s.kind === 'note')
  if (first?.kind === 'note' && first.index !== selected.value) select(first.index)
}
/** Grava a letra sem perder a cor dela, o texto acima e a tradução. */
function saveLyrics(changes: LyricChange[]) {
  return setLyrics(
    changes.map((item) => {
      const source = item.append ? undefined : score.value.groups[item.group]?.lyric
      return source === undefined ? item : { ...item, lyric: withLyric(source, item.lyric) }
    }),
  )
}
/** Passar de um campo a outro pode gravar os dois quase juntos: espere a vez. */
async function savePanelHeading(changes: HeaderChange[]) {
  await idle()
  await changeHeading(changes)
}
// Pelo painel, escrever um campo já o mostra na partitura. O modo não depende do título.
async function changeHeading(changes: HeaderChange[]) {
  const titled = changes.some((c) => c.name !== 'mode' && c.value && c.value !== untitled)
  if ((await setMetadata(changes)) && titled)
    engraving.value.title = true
}
async function saveAnnotations(lyric: string) {
  const group = annotationGroup.value
  if (group === undefined) return
  if (await setLyrics([{ group, lyric, joined: score.value.groups[group].joined }]))
    annotationGroup.value = undefined
}
async function saveMetadata(changes: HeaderChange[], style: Engraving) {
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
  if (!cleans(options)) return notify('Escolha acima o que retirar.')
  const before = JSON.stringify(score.value.groups)
  if (!(await change({ type: 'clean', options }))) return
  cleaning.value = false
  if (JSON.stringify(score.value.groups) === before)
    notify('A partitura já não tem os sinais escolhidos. Nada mudou.')
}
// O tour mostra a janela com a peça aberta, ou com o exemplo a partir da tela inicial.
async function startTour() {
  if (welcome.value) await load('example')
  if (welcome.value || !score.value) return
  chooseTool()
  closeMenu()
  closeInline()
  guide.value = undefined
  view.value = 0
  workspace.value?.scrollTo(0, 0)
  await nextTick()
  tourToolbar.value = true
  tour.value = true
}
function endTour() {
  tourToolbar.value = false
  tourTab.value = undefined
  tour.value = invite.value = false
  markTour()
}
function switchPiece(index:number) {
  if (index===piece.value || !editable.value) return
  piece.value=index
  selected.value=0
  anchor.value=picked.value=undefined
}
async function openPrint(indices?:number[]) {
  if (!(await prepareOutput('A impressão não foi aberta', true))) return
  if (!editable.value || !score.value) return
  stop()
  if (modern.value && !indices) return modernPages.value?.print()
  printIndices.value=indices
  printing.value = true
}
const workspace = ref<HTMLElement>()
const zoom = ref(100)
// As janelas mostram os próprios avisos: um erro antigo não deve reaparecer nelas.
watch(
  () => dialog.value || printing.value,
  (open) => open && failed.value && dismiss(),
)
const fields = computed(() => lyricFields(score.value?.groups ?? []))
const currentGroup = computed(
  () =>
    score.value?.groups.findIndex((group) =>
      group.symbols.some((s) => s.kind === 'note' && s.index === selected.value),
    ) ?? -1,
)

// Seleção que não é só um trecho de notas: textos, neumas, barras ou notas avulsas. Ela deixa de
// valer quando a partitura ou a nota atual mudam por outro caminho.
const picked = shallowRef<{ keys: string[]; score: Score; selected: number; anchor?: number }>()
const elements = computed(() => {
  const p = picked.value
  const valid =
    p && p.score === score.value && p.selected === selected.value && p.anchor === anchor.value
  return valid ? p.keys : []
})
const elementNotes = computed(() => pickedNotes(elements.value))
/** Notas selecionadas que não são vizinhas. */
const scattered = computed(() =>
  elementNotes.value.length && !consecutive(elementNotes.value) ? elementNotes.value : undefined,
)
function currentKeys() {
  if (elements.value.length) return elements.value
  const bar = selectedBar.value
  if (bar) return [eraseKey('control', bar.group, bar.ordinal)]
  if (selectionCleared.value || !note.value) return []
  const { first, last } = range.value ?? { first: selected.value, last: selected.value }
  return Array.from({ length: last - first + 1 }, (_, i) => noteKey(first + i))
}
function pick(keys: string[], how: PickMode) {
  closeBooklet()
  closeMenu()
  stop()
  const now = how === 'set' ? [] : currentKeys()
  const next =
    how === 'toggle' && now.includes(keys[0])
      ? now.filter((key) => key !== keys[0])
      : [...new Set([...now, ...keys])]
  setElements(next)
  if (how === 'set' && next.length === 1) void focusSelection(next[0])
  else if (next.length > 1 && !pickedNotes(next).length &&
      editable.value && mode.value === 'select' && !maestroOpen.value &&
      (docked.value || view.value <= 1)) {
    panel.value = 'notes'
    palettePanel.value?.focusSection('element')
  }
}
function setElements(keys: string[]) {
  selectedBar.value = picked.value = undefined
  const chosen = pickedNotes(keys)
  noteChosen.value = chosen.length > 0
  selectionCleared.value = !keys.length
  // Um trecho de notas continua a ser o trecho de sempre.
  if (consecutive(chosen)) {
    select(chosen[0])
    if (chosen.length > 1) select(chosen[chosen.length - 1], true)
    if (chosen.length === keys.length) return
  } else if (chosen.length) select(chosen[chosen.length - 1])
  else {
    anchor.value = undefined
    if (!keys.length) return
    const target = readEraseKey(keys[0])
    const group = groupOf(target, score.value.groups)
    const owner = group === undefined ? undefined : score.value.groups[group]
    if (keys.length === 1 && owner && target.kind === 'control') {
      const symbol = groupControls(owner)[target.ordinal]
      if (symbol?.kind === 'division' || symbol?.kind === 'break') {
        selectedBar.value = { group: group!, ordinal: target.ordinal, symbol }
        return
      }
    }
    // F2, comentários e texto acima seguem a sílaba do elemento.
    const first = owner?.symbols.find((s) => s.kind === 'note')
    if (first?.kind === 'note') select(first.index)
  }
  picked.value = { keys, score: score.value, selected: selected.value, anchor: anchor.value }
}
const inkKeys = computed(() => elements.value.filter(inkKind))
const chosenInk = computed(() => inkOf(inkKeys.value[0] ?? '', score.value?.groups ?? []))
/** Cor e tamanho do estilo da partitura, que valem para quem não tem os próprios. */
function baseInk(kind?: InkKind): Required<Ink> {
  const style = engraving.value
  const { textSize, aboveSize } = pixelBases(style, score.value?.lines ?? 4)
  const above = kind === 'above' || kind === 'aboveNote'
  const size = above
    ? (aboveSize * style.aboveSize) / 100
    : ((textSize * style.textSize) / 100) * (kind === 'translation' ? 0.8 : 1)
  return {
    color: above ? style.aboveColor : style.textColor,
    points: Math.round(((size * 210) / paperWidth) * pointsPerMm * 10) / 10,
  }
}
async function changeInk(patch: Ink) {
  const keys = elements.value
  const operations = inkOperations(inkKeys.value, patch, score.value.groups)
  closeMenu()
  if (!operations.length)
    return notify('Este texto tem partes com formatação própria. Mude a cor dele em Código.')
  if (await changeAll(operations)) setElements(keys)
}
/** Um comando de passagem que conserva o que está selecionado além das notas. */
async function changeChosen(type: Passage, delta = 0, details: object = {}) {
  const keys = elements.value
  const target = piece.value
  if (!(await passage(type, delta, details, scattered.value))) return
  if (!keys.length || piece.value !== target) return
  // O comando pode ter tirado um sinal que estava selecionado.
  if (type !== 'duplicate' && type !== 'copy') setElements(withoutAttached(keys, true))
}

// Com uma sílaba aberta, os comandos não alcançam as notas das outras.
const activeNote = computed(() => {
  // Só a letra ou um neuma está selecionado: os comandos de nota não têm alvo.
  if (selectionCleared.value || selectedBar.value || (elements.value.length && !elementNotes.value.length)) return
  return lockedGroup.value === undefined || currentGroup.value === lockedGroup.value
    ? note.value
    : undefined
})
const syllableTarget = computed(() => {
  if (selectionCleared.value || selectedBar.value) return -1
  if (elements.value.length && !elementNotes.value.length) {
    const group = elements.value.length === 1
      ? groupOf(readEraseKey(elements.value[0]), score.value?.groups ?? [])
      : undefined
    return group ?? -1
  }
  return currentGroup.value
})
const pasteTarget = computed(() => !!activeNote.value ||
  (!notes.value.length && !selectedBar.value && !elements.value.length && lockedGroup.value === undefined))
const chosenNotes = computed(() => {
  if (!activeNote.value) return []
  if (scattered.value) return scattered.value.map((index) => notes.value[index])
  return range.value ? notes.value.slice(range.value.first, range.value.last + 1) : [activeNote.value]
})
const lockedRange = computed<Range | undefined>(() => {
  const group = lockedGroup.value === undefined ? undefined : score.value?.groups[lockedGroup.value]
  const inside = group?.symbols.filter((s) => s.kind === 'note') ?? []
  return inside.length ? { first: inside[0].index, last: inside.at(-1)!.index } : undefined
})

// O leitor de tela não percorre a pauta em SVG. Anuncie a nota ou o trecho selecionado.
const announcement = ref('')
watch([note, range, () => elements.value, selectionCleared, playing, view], () => {
  if (playing.value) return
  if (view.value === 2 || document.activeElement instanceof HTMLTextAreaElement) {
    announcement.value = ''
  } else if (elements.value.length) {
    announcement.value = `${elements.value.length} elemento(s) selecionado(s)`
  } else if (range.value) {
    announcement.value = `Trecho selecionado: notas ${range.value.first + 1} a ${range.value.last + 1}`
  } else if (note.value && activeNote.value) {
    const lyric = plainText(score.value.groups[currentGroup.value]?.lyric ?? '')
    announcement.value =
      `Nota ${selected.value + 1} de ${notes.value.length}: ` +
      (pitchNames[note.value.pitch ?? ''] || note.value.position) +
      ', ' +
      note.value.shape +
      (lyric ? ', sílaba ' + lyric : '')
  } else announcement.value = ''
})
const sheet = ref<InstanceType<typeof Sheet>>()
const context = ref<ContextTarget>()
const paletteDrag = ref<Action>()
const highlight = ref<Range>()
const codeMatches = shallowRef<Set<number>>()
const inlineTarget = ref<number>()
const inlineLyric = ref<InstanceType<typeof InlineLyric>>()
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
  const chosen = (index: number) =>
    scattered.value ? scattered.value.includes(index) : index >= first && index <= last
  return (
    score.value?.groups.filter((g) =>
      g.symbols.some((s) => s.kind === 'note' && chosen(s.index)),
    ) ?? []
  )
})
const count = computed(() => (range.value ? range.value.last - range.value.first + 1 : 1))
const textTarget = ref<SheetTextTarget>()
/** A sílaba de onde sai a capitular: a primeira que tem letra. */
const initialGroup = computed(() => score.value?.groups.findIndex((g) => plainText(g.lyric)) ?? -1)
function openText(target: SheetTextTarget) {
  if (editable.value) textTarget.value = target
}
async function changeInitial(letter: string) {
  const group = initialGroup.value
  const { lyric, joined } = score.value.groups[group]
  await setLyrics([{ group, lyric: withInitialLetter(lyric, letter), joined }])
}
/** O estilo desta partitura sem a capitular. Fica no arquivo, para não mudar as outras. */
const withoutInitial = () => ({
  name: styleHeader,
  value: styleText({ ...engraving.value, initialLines: '0' }),
})
function initialDropped() {
  picked.value = undefined
  notify('A capitular voltou para a letra, só nesta partitura. O estilo dela fica no arquivo. Ctrl+Z desfaz.')
}
/** A letra volta para a sílaba. O texto não muda. */
async function dropInitial() {
  await styles.flush()
  if (await setMetadata([withoutInitial()])) initialDropped()
}
function runText(command: 'text' | 'appearance' | 'remove') {
  const role = textTarget.value!.role
  closeMenu()
  if (command === 'appearance') return openAppearance()
  if (command === 'remove') return void erase(readEraseKey(role))
  if (role === 'initial') void editInline(initialGroup.value)
  else editHeading(role)
}
function closeMenu() {
  context.value = undefined
  textTarget.value = undefined
  highlight.value = undefined
}
function openMenu(t: ContextTarget) {
  stop()
  dismiss()
  closeMenu()
  // O menu vale para o que está sob o ponteiro, ou para a seleção de que ele faz parte.
  if (t.nabc?.unit !== undefined) {
    const key = eraseKey('nabc', t.group, t.nabc.segment, t.nabc.layer, t.nabc.unit)
    if (!elements.value.includes(key)) setElements([key])
  } else if (t.key && inkKind(t.key)) {
    if (!elements.value.includes(t.key)) setElements([t.key])
  } else if (t.index !== undefined && !inRange(t.index)) move(t.index)
  if (t.nabc && t.direct) return editNabc(t)
  context.value = t
}
const menuNotes = computed(() => {
  const t = context.value
  if (!t || t.index === undefined || t.nabc) return []
  if (scattered.value?.includes(t.index)) return scattered.value.map((index) => notes.value[index])
  if (range.value && inRange(t.index))
    return notes.value.slice(range.value.first, range.value.last + 1)
  return notes.value.slice(t.index, t.index + 1)
})
const menuText = computed(() => {
  const kind = context.value?.key ? inkKind(context.value.key) : undefined
  if (!kind || context.value?.ordinal !== undefined) return
  return { kind, ink: chosenInk.value, base: baseInk(kind), count: inkKeys.value.length }
})
function runMenu(command: string) {
  const t = context.value
  if (!t) return
  const { group, index, ordinal } = t
  if (command === 'removeSign') return void operate({ type: 'removeSign', group, ordinal: ordinal! })
  closeMenu()
  const above = aboveIndex(score.value.groups[group], index)
  switch (command) {
    case 'text': {
      const target = readEraseKey(t.key!)
      if (target.kind === 'lyric') return void editInline(group)
      if (target.kind === 'translation') return void translate(group)
      return editAbove(group, target.kind === 'aboveNote' ? target.index : undefined)
    }
    case 'lyric':
      return void editInline(group)
    case 'above':
      return editAbove(group, above)
    case 'translation':
      return void translate(group)
    case 'comment':
      return editComment(group)
    case 'break':
      return toggleBreak(group)
    case 'nabc':
      return editNabc(t)
    case 'appearance':
      return openAppearance()
    case 'options':
      return openAdjust(index)
    case 'split':
      return openSplit(group)
    case 'remove':
      return apply('remove')
  }
}
// O clique na pauta encaminha ao painel que já edita aquele tipo de elemento.
function paletteSection(key: string): string | undefined {
  const target = readEraseKey(key)
  switch (target.kind) {
    case 'note': return 'Neumas simples'
    case 'control': {
      const group = score.value?.groups[target.group]
      const kind = group && groupControls(group)[target.ordinal]?.kind
      if (kind === 'division') return 'Divisões'
      if (kind === 'clef' || kind === 'break') return 'Claves e quebras'
      if (kind === 'accidental' || kind === 'custos') return 'Acidentes e custos'
      return
    }
    default: return contextualActions.value.length ? 'element' : undefined
  }
}
/** A identidade de um sinal escrito é o grupo e a ordem entre os controles. */
const selectedControl = computed(() => {
  if (selectedBar.value) return selectedBar.value
  if (elements.value.length !== 1) return
  const target = readEraseKey(elements.value[0])
  if (target.kind !== 'control') return
  const group = score.value?.groups[target.group]
  const symbol = group && groupControls(group)[target.ordinal]
  if (symbol) return { group: target.group, ordinal: target.ordinal, symbol }
})
const selectedClef = computed(() => {
  const symbol = selectedControl.value?.symbol
  return symbol?.kind === 'clef' ? symbol : undefined
})
function canMoveClef(delta: number) {
  const clef = selectedClef.value
  return !!clef && validClefLine(clef.line + delta, score.value?.lines ?? 4)
}
function moveClef(delta: number) {
  const clef = selectedClef.value
  if (!clef || !canMoveClef(delta)) return
  return replaceSelectedSign(clefSign({ ...clef, line: clef.line + delta }))
}
const selectedElement = computed(() => elements.value.length === 1 ? readEraseKey(elements.value[0]) : undefined)
const selectedAttachment = computed(() => {
  const target = selectedElement.value
  if (target && 'index' in target &&
      ['mora', 'horizontal', 'vertical', 'special', 'bracket', 'choral', 'nabcChoral'].includes(target.kind))
    return target.index
})
const contextualActions = computed<string[]>(() => {
  if (elements.value.length > 1 && !elementNotes.value.length) return ['edit.delete']
  switch (selectedElement.value?.kind) {
    case 'lyric': return ['lyrics.inline', 'edit.delete']
    case 'translation': return ['lyrics.translate', 'edit.delete']
    case 'above':
    case 'aboveNote': return ['lyrics.above', 'edit.delete']
    case 'chord':
    case 'chordNote': return ['lyrics.chord', 'edit.delete']
    case 'comment': return ['lyrics.comment', 'edit.delete']
    case 'initial': return ['lyrics.initial', 'view.appearance', 'edit.delete']
    case 'title':
    case 'subtitle':
    case 'commentary':
    case 'mode': return ['file.metadata', 'view.appearance', 'edit.delete']
    case 'mora':
    case 'horizontal':
    case 'vertical':
    case 'special':
    case 'bracket':
    case 'choral':
    case 'nabcChoral': return ['note.advanced', 'edit.delete']
    default: return []
  }
})
const selectionSection = computed(() => {
  const bar = selectedBar.value
  if (bar) return paletteSection(eraseKey('control', bar.group, bar.ordinal))
  if (elements.value.length === 1) return paletteSection(elements.value[0])
  if (contextualActions.value.length) return 'element'
})
// Conserva a vista Texto/Inspecionar e a escolha de recolher o painel. Ao expandi-lo,
// ele já estará no tipo selecionado. Não muda a aba durante inserção ou arraste de ferramentas.
async function focusSelection(key: string) {
  if (!editable.value || mode.value !== 'select' || (!docked.value && view.value > 1) || maestroOpen.value) return
  if (readEraseKey(key).kind === 'nabc') {
    detail.value = undefined
    nabcEditing.value = true
    panel.value = 'nabc'
    return
  }
  const section = paletteSection(key)
  if (!section) return
  panel.value = 'notes'
  if (section !== 'element' && !paletteOpen.value.includes(section)) paletteOpen.value = [...paletteOpen.value, section]
  await nextTick()
  palettePanel.value?.focusSection(section)
  if (sidebar.value) {
    await nextTick()
    paletteScroll.value?.querySelector('[data-section="' + section + '"]')?.scrollIntoView({ block: 'nearest' })
  }
}
// O editor NABC usa o neuma escolhido, inclusive quando a nota do cursor não mudou.
const detail = shallowRef<{ target: ContextTarget; selected: number; keys: string; score: Score }>()
const pickedNabcTarget = computed<ContextTarget | undefined>(() => {
  if (elements.value.length !== 1) return
  const picked = readEraseKey(elements.value[0])
  if (picked.kind !== 'nabc') return
  const { group, segment, layer, unit } = picked
  return { group, nabc: { segment, layer, unit }, x: 0, y: 0 }
})
const optionsTarget = computed<ContextTarget | undefined>(() => {
  if (selectionCleared.value || selectedBar.value) return
  const asked = detail.value
  if (asked && asked.selected === selected.value && asked.score === score.value &&
      asked.keys === elements.value.join()) return asked.target
  if (pickedNabcTarget.value) return pickedNabcTarget.value
  if (!activeNote.value && (elements.value.length || lockedGroup.value === undefined)) return
  const group = lockedGroup.value ?? currentGroup.value
  if (group < 0 || !score.value?.groups[group]) return
  return { group, index: group === currentGroup.value ? selected.value : undefined, x: 0, y: 0 }
})
let revision = 0
const optionsKey = computed(() => {
  // Cada mudança na peça refaz o painel, que lê a nota uma vez só.
  void score.value
  const t = optionsTarget.value
  return [++revision, t?.group, t?.index, range.value?.first, range.value?.last].join()
})
function editSelectedNabc() {
  const target = pickedNabcTarget.value ?? (activeNote.value
    ? { group: currentGroup.value, index: selected.value, x: 0, y: 0 }
    : undefined)
  if (target) editNabc(target)
}
function editNabc(target?: ContextTarget) {
  if (!editable.value || !score.value) return
  closeMenu()
  if (target?.index !== undefined && !inRange(target.index)) move(target.index)
  detail.value = target && { target, selected: selected.value, keys: elements.value.join(), score: score.value }
  nabcEditing.value = true
  showPanel('nabc')
}
/** Com a aba NABC aberta, um clique em um neuma antigo já mostra a transcrição dele. */
watch(pickedNabcTarget, (target) => {
  if (!target || panel.value !== 'nabc' || !sidebar.value || nabcTool.value) return
  detail.value = undefined
  nabcEditing.value = true
})
function openAdjust(index?: number, figures = false) {
  if (!editable.value || (!activeNote.value && index === undefined)) return
  closeMenu()
  dismiss()
  if (index !== undefined) move(index)
  openFigures.value = figures
  if (figures) figureRequest.value++
  adjusting.value = true
}
function openSplit(group: number) {
  if (!editable.value || group < 0) return
  closeMenu()
  dismiss()
  splitGroup.value = group
}
async function splitSyllable(op: Operation) {
  stop()
  if (await change(op)) splitGroup.value = undefined
}
const issues = computed(() => (score.value ? nabcIssues(score.value, engraving.value) : []))
const issueIndex = ref(0)
watch(issues, () => (issueIndex.value = 0))
function reviewNabc() {
  const problem = issues.value[issueIndex.value]
  if (!problem || !editable.value) return
  issueIndex.value = (issueIndex.value + 1) % issues.value.length
  const { group, index, segment, layer } = problem
  leaveForPanel()
  chooseTool()
  if (index !== undefined) move(index)
  editNabc({ group, index, nabc: { segment, layer }, x: 0, y: 0 })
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
function leaveForSheet(event?: PointerEvent) {
  codeEditor.value?.leaveCode()
  // Ctrl ou Shift + clique junta outro elemento à barra selecionada.
  if (event?.ctrlKey || event?.metaKey || event?.shiftKey) return
  selectedBar.value = undefined
}
function replaceDivision(sign: string) {
  if (selectedBar.value?.symbol.kind === 'division') return replaceSelectedSign(sign)
}
async function replaceSelectedSign(sign: string) {
  const target = selectedControl.value
  if (!editable.value || !target) return
  if (target.symbol.kind === 'division' && target.symbol.sign === sign) return
  if (target.symbol.kind === 'clef' && clefSign(target.symbol) === sign) return
  const targetPiece = piece.value
  const targetOpened = opened.value
  stop()
  if (!await change({
    type: target.symbol.kind === 'division' ? 'replaceDivision' : 'replaceSign',
    group: target.group, ordinal: target.ordinal, sign,
  })) return
  const revision = score.value
  await nextTick()
  if (piece.value !== targetPiece || opened.value !== targetOpened || score.value !== revision ||
      selectedBar.value || elements.value.length || noteChosen.value || selectionCleared.value) return
  const group = revision?.groups[target.group]
  const symbol = group && groupControls(group)[target.ordinal]
  if (symbol?.kind !== target.symbol.kind) return
  setElements([eraseKey('control', target.group, target.ordinal)])
  closeMenu()
}
function selectBar(bar: NonNullable<typeof selectedBar.value>) {
  closeBooklet()
  closeMenu()
  stop()
  anchor.value = picked.value = undefined
  noteChosen.value = false
  selectionCleared.value = false
  selectedBar.value = bar
  if (!erasing.value) void focusSelection(eraseKey('control', bar.group, bar.ordinal))
  if (erasing.value) apply('remove')
}
/** A quebra que já existe entre uma sílaba e a seguinte, ou o lugar para uma nova. */
function breakAfter(from: number) {
  const groups = score.value?.groups ?? []
  if (from < 0) return
  const next = groups.findIndex(
    (g, i) => i > from && g.symbols.some((s) => s.kind === 'note' || s.kind === 'clef'),
  )
  for (let group = from; group < (next < 0 ? groups.length : next); group++) {
    const ordinal = groupControls(groups[group]).findIndex((s) => s.kind === 'break')
    if (ordinal >= 0) return { group, ordinal }
  }
  return next < 0 ? undefined : { group: next, ordinal: undefined }
}
const lineBreak = computed(() => breakAfter(selectedBar.value?.group ?? syllableTarget.value))
/** O que o menu oferece vale para a sílaba clicada, e não para a selecionada. */
const menuBreak = computed(() => {
  if (!context.value || lockedGroup.value !== undefined) return
  const place = breakAfter(context.value.group)
  return place && (place.ordinal === undefined ? 'add' : 'undo')
})
function toggleBreak(group?: number) {
  const place = group === undefined ? lineBreak.value : breakAfter(group)
  if (!editable.value || lockedGroup.value !== undefined || (group === undefined && !selectedBar.value && syllableTarget.value < 0)) return
  if (!place) return notify('Não há música depois desta sílaba para começar outra linha.')
  // A barra e o asterisco que seguem a sílaba ficam na mesma linha que ela.
  void operate(
    place.ordinal === undefined
      ? { type: 'sign', group: place.group, anchor: null, after: false, sign: 'z' }
      : { type: 'removeSign', group: place.group, ordinal: place.ordinal },
  )
}
/** Grupo que está recebendo um canto; as escolhas do seletor vão para ele. */
const addingTo = ref<number>()
const gregobaseGroup = ref<number>()
// O projeto aberto não pode entrar nele mesmo.
const addableRecent = computed(() => recent.value.filter((file) => file.path !== savedPath.value))
async function chooseChant(id: number, clean: Clean) {
  stop()
  const group = gregobaseGroup.value
  if (group === undefined) {
    if (await openGregobase(id, clean)) gregobase.value = false
  } else if (await projectAdd(group, 'project_add_gregobase', { id, clean })) {
    closeGregobase()
  }
}
function closeGregobase() {
  gregobase.value = false
  gregobaseGroup.value = undefined
}
async function startAdding(group: number) {
  if (!(await prepareOutput('O canto não foi adicionado'))) return
  stop()
  void refreshRecent()
  newScore()
  addingTo.value = group
}
async function addChant(choice: 'blank' | 'gregobase' | 'file' | string[]) {
  const group = addingTo.value
  if (group === undefined) return
  creating.value = false
  addingTo.value = undefined
  folioFiles.close()
  if (choice === 'gregobase') {
    gregobaseGroup.value = group
    gregobase.value = true
  } else if (choice === 'file') await projectAdd(group, 'project_import')
  else if (Array.isArray(choice)) await projectAdd(group, 'project_add_recent', { paths: choice })
  else if (await projectBlank(group)) {
    if (view.value === 2 || preferences.value.interfaceProfile === 'beginner') view.value = 0
    chooseMode('select')
    await nextTick()
    if (preferences.value.interfaceProfile === 'beginner') starterInput.value?.focus()
  }
}
// Nada é desenhado até o Rust dizer se há um arquivo a abrir.
const editorOpen = computed(() => !welcome.value && opened.value > 0)
const blank = computed(() => starting.value && !pending.value &&
  notes.value.length === 1 && notes.value[0].position === 'g' &&
  notes.value[0].shape === 'Punctum' && fields.value.length === 1 && fields.value[0].lyric === 'A')
watch([opened, piece], () => (starter.value = ''))
const starterInput = ref<HTMLInputElement>()
async function blankScore() {
  const before = opened.value
  await load('new')
  if (opened.value === before || preferences.value.interfaceProfile !== 'beginner') return
  view.value = 0
  chooseMode('select')
  await nextTick()
  starterInput.value?.focus()
}
/** Descartar a cópia não tem volta: o primeiro clique só pergunta. */
const discarding = ref(false)
function declineRecovery() {
  discardRecovery()
  if (blank.value && !dirty.value && preferences.value.start !== 'blank') welcome.value = true
}
async function createSyllables() {
  if (!starterDraft.value) return true
  if (!blank.value) {
    view.value = 0
    chooseMode('select')
    fail('A partitura já foi editada. Limpe o campo de letra inicial para continuar.')
    return false
  }
  if (!(await startWithLyrics(starter.value))) return false
  starter.value = ''
  return true
}
// Diz o que dá para fazer com o que está selecionado agora.
const guidance = computed(() => {
  if (bookletTool.value) return 'Clique no intervalo destacado entre as pautas.'
  if (mode.value === 'select' && selectedClef.value) return 'Use ↑ ↓ para mudar a linha da clave ou escolha outra no painel lateral.'
  if (preferences.value.interfaceProfile === 'beginner') {
    if (viewTool.value === 'hand' || viewTool.value === 'zoom') return 'Arraste ou clique na pauta. Use Voltar a selecionar para editar.'
    if (erasing.value) return 'Clique no elemento que deseja apagar. Use Desfazer para recuperar.'
    if (writing.value) return 'Clique onde o texto deve começar. Use Voltar a selecionar para terminar.'
    if (tool.value || nabcTool.value) return 'Clique na pauta para inserir. Para terminar, clique em Voltar a selecionar.'
    if (range.value) return 'Trecho selecionado. Mudar forma altera todas as notas selecionadas.'
    if (elements.value.length || selectedBar.value) return 'Elemento selecionado. Clique duas vezes para editar ou use a borracha para apagar.'
    if (!noteChosen.value) return 'Clique em uma nota para editá-la ou use Inserir notas para acrescentar outra.'
    return 'Arraste a nota para mudar a altura. Na aba Notação, insira notas ou mude a forma.'
  }
  if (viewTool.value === 'hand') return 'Arraste para mover a folha. Nada nela é alterado · Esc sai'
  if (viewTool.value === 'zoom')
    return 'Clique para ampliar ou arraste sobre um trecho · Shift + clique afasta · Esc sai'
  if (erasing.value) return 'Clique em qualquer elemento da folha para apagar só ele · Esc sai'
  if (writing.value) return 'Clique onde o texto deve começar · clique em um texto que já existe para mudá-lo · Esc sai'
  if (tool.value) return 'Cada clique na pauta insere. Para selecionar, use Esc ou o botão direito'
  if (nabcTool.value) return 'Clique em uma nota da pauta para inserir o neuma. Para selecionar, use Esc'
  if (selectedBar.value?.symbol.kind === 'break') return 'Quebra de linha selecionada · Delete ou Ctrl+Enter desfaz'
  if (selectedBar.value) return 'Escolha outra divisão no painel lateral · Delete apaga · Insert põe uma nota depois'
  if (elements.value.length)
    return 'Delete apaga · clique duplo edita · Ctrl + clique acrescenta ou tira · Shift + clique estende'
  if (range.value) return 'Trecho selecionado · Ctrl+C copia · ↑ ↓ transpõe · Delete apaga'
  if (!activeNote.value) return 'Escolha uma forma na paleta e clique na pauta'
  return 'Arraste a nota ou use ↑ ↓ para mudar a altura · Delete apaga · clique duplo na sílaba para escrever'
})
function toggleEraser() {
  const next = !erasing.value
  chooseTool()
  leaveKeyboard()
  erasing.value = next
}
async function erase(target: EraseTarget) {
  if (!editable.value || !score.value) return
  if (target.kind === 'initial') return dropInitial()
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
  const group = syllableTarget.value
  if (!editable.value || group < 0) return
  chooseTool()
  closeMenu()
  lockedGroup.value = group
  // A janela abre pronta para compor o melisma.
  if (engraving.value.notes) chooseTool('punctum')
}
function closeSyllable() {
  chooseTool()
  leaveKeyboard()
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
const rhythm: Action[] = ['mora', 'horizontal', 'vertical']
/** Comandos que valem para o trecho inteiro, e não só para uma nota. */
const collective = (action: Action) =>
  action in simpleShapes || action === 'remove' || rhythm.includes(action)
const inRange = (index: number) =>
  elementNotes.value.includes(index) ||
  (!!range.value && index >= range.value.first && index <= range.value.last)
function onNote(index: number, action: Action) {
  closeMenu()
  if (!collective(action) || !inRange(index)) move(index)
  apply(action)
}
function onMark(index: number, sign: string) {
  if (!inRange(index)) return void operate({ type: 'mark', index, sign })
  closeMenu()
  void changeChosen('mark', 0, { sign })
}
/** O neuma da nota atual: o ataque vale para a primeira nota dele, e a liquescência, para a última. */
const activeNeume = computed(() => {
  const note = activeNote.value
  const symbols = score.value?.groups[currentGroup.value]?.symbols
  if (!note || !symbols) return
  const own = symbols.filter((s) => s.kind === 'note')
  const first =
    own.find((n) => n.glyph && n.index <= note.index && n.index + n.glyph.count > note.index) ?? note
  const end = first.index + (first.glyph?.count ?? 1) - 1
  return { first, last: own.find((n) => n.index === end) ?? note }
})
const endings: Record<string, string> = {
  '~': 'Deminutus',
  '<': 'AuctusAscending',
  '>': 'AuctusDescending',
}
function markFromPalette(sign: string) {
  const neume = activeNeume.value
  if (!neume || !editable.value) return
  chooseTool(undefined, true)
  if (sign === '-') void operate({ type: 'mark', index: neume.first.index, sign })
  else if (endings[sign])
    void operate({
      type: 'mark',
      index: neume.last.index,
      sign: neume.last.liquescence === endings[sign] ? 'normal' : sign,
    })
  else onMark(selected.value, sign)
}
// Aplicar um sinal da paleta encerra a ferramenta em uso, mas mantém o trecho selecionado.
function editFromPalette(action: Action) {
  chooseTool(undefined, true)
  apply(action)
}
/** Põe uma divisão depois da nota atual, ou do trecho, como um clique logo depois dela na pauta. */
function placeAfter(shape: Tool) {
  const anchor = Math.max(range.value?.last ?? selected.value, ...elementNotes.value)
  const group = score.value.groups.findIndex((g) =>
    g.symbols.some((s) => s.kind === 'note' && s.index === anchor),
  )
  if (!activeNote.value || group < 0) return
  chooseTool(undefined, true)
  place({ group, anchor, after: true, position: 'g', shape })
}
function navigateCode({ first, last }: Range, typed: boolean) {
  if (!editable.value || last >= notes.value.length) return
  // Na janela da sílaba, o cursor pode passar para outra.
  if (lockedGroup.value !== undefined) {
    const group = score.value.groups.findIndex((g) =>
      g.symbols.some((s) => s.kind === 'note' && s.index === first),
    )
    if (group >= 0) lockedGroup.value = group
  }
  const added = typed && keyboardEntry.value && notes.value.length > written
  written = notes.value.length
  if (first === last) {
    chooseTool()
    move(first)
    if (added) hear(Promise.resolve(note.value))
  } else span(first, last)
}
function span(first: number, last: number) {
  selectedBar.value = undefined
  closeMenu()
  chooseTool()
  select(first)
  select(last, true)
  selectionCleared.value = false
  noteChosen.value = true
}
function dragFromPalette(action: Action) {
  paletteDrag.value = action
  chooseTool(action in tools ? (action as Tool) : undefined, collective(action))
}
function finishDrop() {
  paletteDrag.value = undefined
  chooseTool(undefined, true)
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
  const changes: LyricChange[] = [{ group, lyric: text, joined: current.joined, append: false }]
  const next = fields.value.find((f) => f.group > group && f.musical)
  if (joined !== undefined)
    changes.push({
      group: next?.group ?? group + 1,
      lyric: next?.lyric ?? '',
      joined,
      append: !next,
    })
  if (await saveLyrics(changes)) {
    closeInline()
    if (joined !== undefined) await editInline(next?.group ?? group + 1)
  }
}
function selectionAction(type: Passage, delta = 0) {
  stop()
  if (type === 'delete' && elements.value.length) return removeElements()
  // Colar em uma peça vazia é válido; em outra seleção, nunca use a última nota oculta.
  if (type === 'paste' ? !copied.value || !pasteTarget.value : !activeNote.value) return
  if (elements.value.length && !range.value && ['copy', 'cut', 'duplicate'].includes(type))
    if (elementNotes.value.length !== 1)
      return notify('Copiar, recortar e duplicar valem para notas seguidas.')
  if (type === 'delete' || type === 'cut') {
    removing.value = type
    return
  }
  if (type === 'paste') void passage(type, delta)
  else void changeChosen(type, delta)
}
/** Apaga tudo o que está selecionado. Se houver notas, pede confirmação. */
function removeElements() {
  if (!editable.value) return
  if (elementNotes.value.length) removing.value = 'delete'
  else dropElements()
}
async function dropElements() {
  const rest = elements.value.filter((key) => key !== 'initial')
  if (rest.length === elements.value.length) return void eraseElements(rest)
  if (!rest.length) return dropInitial()
  await styles.flush()
  if (await eraseElements(rest, [withoutInitial()])) initialDropped()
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
  if (removing.value === 'delete' && elements.value.length) dropElements()
  else void passage(removing.value)
  removing.value = undefined
}
watch([view, piece], () => {
  closeMenu()
  closeInline()
  removing.value = undefined
  if (inspecting.value) anchor.value = undefined
})
async function editLyric(group: number) {
  if (blank.value && lockedGroup.value === undefined) {
    view.value = 0
    chooseMode('select')
    await nextTick()
    starterInput.value?.focus()
    return
  }
  if (!editable.value || !fields.value.length) return
  chooseTool()
  leaveKeyboard()
  view.value = 4
  await nextTick()
  textPanel.value?.focusLyric(group)
}

// Na janela da sílaba, a letra é escrita ali mesmo.
function openLyrics() {
  if (lockedGroup.value === undefined) {
    if (syllableTarget.value >= 0) void editLyric(syllableTarget.value)
  }
  else void editInline(lockedGroup.value)
}

function updateTempo(event: Event) {
  const input = event.target as HTMLInputElement
  tempo.value = clampTempo(Number(input.value))
  input.value = String(tempo.value)
}

/** A folha segue a largura da janela até alguém escolher um zoom. */
let fitted = true
const clampZoom = (value: number) => Math.max(30, Math.min(400, Math.round(value * 10) / 10))
function magnify(value: number) {
  fitted = false
  zoom.value = clampZoom(value)
}
const zoomTo = (value: number) => {
  trackpad.finish()
  zoomCentre(workspace.value, () => magnify(value))
}
const trackpad = useTrackpad(() =>
  lockedGroup.value === undefined
    ? {
        el: workspace.value, limits: [30, 400], zoom: () => zoom.value, set: magnify,
        direct: viewTool.value && !modern.value ? (value: number) => {
          const zoom = clampZoom(value)
          fitted = false
          return { zoom, width: paperWidth * zoom / 100 }
        } : undefined,
      }
    : {
        el: syllable.value?.paper,
        limits: [100, 500],
        zoom: () => syllableZoom.value,
        set: (value) => syllable.value?.setZoom(value),
      },
)
// Antes de voltar à seleção ou trocar de superfície, fixe o último zoom.
watch([viewTool, view, piece, opened, lockedGroup], trackpad.finish, { flush: 'sync' })
function zoomBy(step: number) {
  trackpad.finish()
  if (lockedGroup.value === undefined) zoomTo(zoom.value + step)
  else syllableZoom.value = Math.max(100, Math.min(500, syllableZoom.value + 2 * step))
}
function resetZoom() {
  trackpad.finish()
  if (lockedGroup.value === undefined) zoomTo(100)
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
  if (next.symbol.kind === 'note') moveAndHear(next.symbol.index)
  else {
    const { group, symbol } = next
    selectBar({
      group,
      symbol,
      ordinal: groupControls(score.value.groups[group]).indexOf(symbol),
    })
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
  if (target >= 0 && target < notes.value.length) moveAndHear(target, extend)
}
function fit() {
  if (workspace.value) magnify(Math.floor(((workspace.value.clientWidth - 64) / paperWidth) * 100))
  fitted = true
}
function move(index: number, extend = false) {
  closeBooklet()
  stop()
  selectedBar.value = picked.value = undefined
  select(index, extend)
  selectionCleared.value = false
  noteChosen.value = true
}
function moveAndHear(index: number, extend = false) {
  const fromElement = !!(selectedBar.value || elements.value.length)
  move(index, extend)
  if (!extend && fromElement) void focusSelection(noteKey(index))
  if (note.value) hear(Promise.resolve(note.value))
}
function selectSheetNote(index: number, extend = false) {
  moveAndHear(index, extend)
  if (!extend) void focusSelection(noteKey(index))
}
function goToStart() {
  move(0)
  noteChosen.value = false
}
function shiftNote(index: number, delta: number) {
  if (!editable.value) return
  move(index)
  const result = edit('step', delta)
  if (result) hear(result)
}
function apply(action: Action, value?: number) {
  stop()
  if (action === 'step' && selectedClef.value) return void moveClef(value ?? 0)
  const bar = selectedBar.value
  if (bar && (action === 'step' || (action === 'insert' && bar.symbol.kind === 'break'))) {
    // Uma barra não tem altura, e a quebra não recebe nota. A seleção continua nela.
    selectedBar.value = bar
    return
  }
  if (bar && action === 'insert') {
    selectedBar.value = undefined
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
    selectedBar.value = undefined
    if (editable.value)
      void operate({ type: 'removeSign', group: bar.group, ordinal: bar.ordinal })
    return
  }
  if (bar) return
  if (action === 'remove' && elements.value.length) return removeElements()
  if (!activeNote.value) return
  if ((range.value || scattered.value) && action === 'step') return selectionAction('transpose', value)
  if (
    action === 'remove' &&
    (range.value || affected.value.some((g) => g.nabc || g.comments.length))
  )
    return selectionAction('delete')
  if ((range.value || scattered.value) && collective(action)) {
    const edit =
      action in simpleShapes ? { type: 'shape', value: { shape: action } } : { type: action }
    return void changeChosen('edit', 0, { edit })
  }
  // Uma nota ou barra nova entra depois do trecho, e não no meio dele.
  if (range.value) select(range.value.last)
  const result = edit(action, value)
  if ((action === 'insert' || action === 'step') && result) hear(result)
}
function place(slot: Insertion) {
  if (!editable.value) return
  stop()
  const { shape, group, anchor, after } = slot
  if (shape in simpleShapes) hear(insert(slot).then((note) => {
    if (note) selectionCleared.value = false
    return note
  }))
  else {
    const sign =
      shape === 'c' || shape === 'f' || shape === 'cb' || shape === 'fb'
        ? shape + slot.line
        : shape in pitchedSigns
          ? slot.position + pitchedSigns[shape as keyof typeof pitchedSigns]
          : signs[shape as keyof typeof signs]
    if (slot.line !== undefined && !validClefLine(slot.line, score.value?.lines ?? 4)) return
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

watch([view, sidebar, reference, () => !!guide.value], async () => {
  // O painel de ajuda é carregado na primeira abertura; espere a pauta encolher.
  if (guide.value) await import('./GuidePanel.vue')
  await nextTick()
  await nextTick()
  if (view.value !== 2 && fitted) fit()
})
watch(opened, async (revision) => {
  const session = restoredSession.value
  if (session) {
    view.value = sessionViews.indexOf(session.view)
    const validPiece = session.piece < pages.value.length
    piece.value = validPiece ? session.piece : 0
    // A troca de peça redefine a seleção. Espere os mesmos observadores
    // usados nas demais aberturas antes de aplicar a posição da sessão.
    magnify(session.zoom)
    await nextTick()
    if (opened.value === revision) {
      const validNote = validPiece && session.selected < notes.value.length
      select(validNote ? session.selected : 0)
      if (validNote && session.anchor !== undefined && session.anchor < notes.value.length)
        anchor.value = session.anchor
    }
    restoredSession.value = undefined
    return
  }
  fitted = true
  await nextTick()
  if (view.value !== 2) fit()
})
// Não guarda conteúdo nem rascunhos. A abertura da sessão é opt-in e só
// referências de documentos efetivamente salvos podem ser retomadas.
watch([opened, savedPath, dirty, busy, welcome, recovery, restoredSession, piece, selected,
  anchor, view, zoom, () => preferences.value.start], () => {
  if (!opened.value || busy.value || recovery.value || restoredSession.value) return
  if (preferences.value.start !== 'restore' || !savedPath.value || welcome.value) {
    writeSession()
    return
  }
  if (dirty.value) return
  writeSession({ path: savedPath.value, piece: piece.value, selected: selected.value,
    anchor: anchor.value, view: sessionViews[view.value], zoom: zoom.value })
})
// Aguarda alterações válidas e já aplicadas ao modelo, sem aplicar rascunhos
// parcialmente, deslocar a seleção, abrir diálogos ou salvar um arquivo novo.
const autoSaveReady = computed(() =>
  preferences.value.autoSave && editorOpen.value && !!savedPath.value &&
  dirty.value && editable.value && !saving.value && !autoSaveBlocked.value &&
  !starterDraft.value && !lyricsChanged.value && !translationChanged.value &&
  !styles.waiting.value && !firstRunPending.value && !incoming.value &&
  !modal.value && !printing.value && !maestroDrawing.value && !context.value && !textTarget.value &&
  !inline.value && !aboveTarget.value && !removing.value
)
watch([autoSaveReady, pages, savedPath, format, opened], ([ready], _, cleanup) => {
  if (!ready) return
  // Reinicia depois de cada revisão e é cancelado ao trocar/fechar documento.
  const timer = setTimeout(() => {
    if (autoSaveReady.value) void write(format.value, false, true)
  }, 5000)
  cleanup(() => clearTimeout(timer))
})
// O arquivo recebido espera o fim da operação ou do diálogo em andamento.
let latestNativeFile = -Infinity
let fallbackDropTimer: ReturnType<typeof setTimeout> | undefined
watch(incoming, (value) => {
  if (value) { latestNativeFile = Date.now(); clearTimeout(fallbackDropTimer) }
}, { flush: 'sync' })
const canOpenIncoming = computed(() =>
    !busy.value && !printing.value && !modal.value && !removing.value &&
    !inline.value && !aboveTarget.value && !context.value && !textTarget.value &&
    !maestroDrawing.value)
watch(
  () => incoming.value && canOpenIncoming.value,
  (ready) => ready && void openIncoming(),
)
watch(incoming, async (value) => {
  if (!value) return
  gregobase.value = false
  await nextTick()
  if (incoming.value) notify('Um arquivo espera para ser aberto. Conclua ou feche a janela atual.')
})
// Salvar com outro nome não troca de peça.
watch(selected, () => (selectionCleared.value = false))
watch([piece, opened], () => {
  selectionCleared.value = false
  // A altura escolhida é a daquela peça.
  if (modernOptions.value.transpose) setTranspose(0)
  aboveTarget.value = undefined
  noteChosen.value = false
})
watch(piece, () => {
  goToStart()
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
/** O menu do WebKit só serve aos campos de texto. Na folha, ele engoliria o próximo clique. */
function nativeMenu(event: MouseEvent) {
  const field = (event.target as Element | null)?.closest?.('input, textarea, [contenteditable]')
  if (!field && !import.meta.env.DEV) event.preventDefault()
}
function trackFocus(event: Event) {
  if (event.type === 'pointerdown') tabbed = false
  else if ((event as KeyboardEvent).key === 'Tab') tabbed = true
}
/** Muitos campos só entregam o valor ao perder o foco. */
async function commitField(field: HTMLElement) {
  field.blur()
  await nextTick()
  await idle()
  await nextTick()
  if (field.isConnected) field.focus({ preventScroll: true })
}
/** Atalhos de arquivo que valem enquanto se escreve a tradução. */
function stripShortcut(event: KeyboardEvent): Promise<unknown> | undefined {
  const chord = shortcutChord(event)
  const action = findShortcut(actionsById.value, shortcuts.value, chord)
  if (action && !action.disabled && fileKeys.has(action.id) && (event.ctrlKey || event.metaKey || event.altKey) && !/^Ctrl\+(?:A|C|X|V|Z|Y|Shift\+Z)$/.test(chord))
    return Promise.resolve(action.run())
}
const fileKeys = new Set(['file.new', 'file.open', 'file.save', 'file.saveAs', 'file.saveAsGabc', 'file.saveAsGly'])
const textKeys = new Set([...fileKeys, 'file.print', 'file.metadata', 'notation.keyboard', 'settings.general', 'help.search'])
const sheetKeys = /^(?:note\.|select\.|lyrics\.|syllable\.|rhythm\.|mark\.|edit\.(?:cut|copy|paste|duplicate|delete)|notation\.break)/
function keydown(event: KeyboardEvent) {
  if (event.isComposing || event.defaultPrevented) return
  if (creating.value) {
    if (event.key === 'Escape') {
      event.preventDefault()
      creating.value = false
      addingTo.value = undefined
    }
    return
  }
  if (printing.value || dialog.value) return
  // Com um arquivo do folheto aberto, os atalhos da partitura oculta não agem.
  if (shownImage.value && event.key === 'Escape') return void (pickedImage.value = undefined)
  if ((folioFiles.file.value || shownImage.value) && !event.ctrlKey && !event.metaKey) return
  if (inline.value || context.value || textTarget.value || aboveTarget.value) return
  if (removing.value) {
    if (event.key === 'Escape') removing.value = undefined
    return
  }
  const chord = shortcutChord(event)
  const command = findShortcut(actionsById.value, shortcuts.value, chord)
  const locked = lockedGroup.value !== undefined
  const inCode = event.target instanceof HTMLTextAreaElement
  const field = event.target instanceof HTMLInputElement || event.target instanceof HTMLSelectElement ? event.target : undefined
  const textInput = inCode || !!field || (event.target instanceof HTMLElement && event.target.isContentEditable)
  const modified = event.ctrlKey || event.metaKey || event.altKey
  const undoing = field && (field instanceof HTMLSelectElement || ['checkbox', 'radio', 'range', 'color'].includes(field.type))
  if (codeEditor.value?.closeSearchOnEscape(event)) return
  // Ctrl+Enter aplica código, enquanto na pauta insere uma quebra.
  if (inCode && codeLoaded.value && chord === 'Ctrl+Enter') {
    event.preventDefault()
    void code.apply()
    return
  }
  const typingEntry = keyboardEntry.value && !modified &&
      (event.key.length === 1 || ['Backspace', 'Delete', 'Enter'].includes(event.key))
  const codeCommand = command?.id.startsWith('code.')
  const history = command?.id === 'edit.undo' || command?.id === 'edit.redo'
  const nativeEditingChord = /^(Ctrl\+(?:A|C|X|V|Z|Shift\+Z|Y))$/.test(chord)
  const allowedInField = (!nativeEditingChord || undoing || (history && inCode && codeLoaded.value)) && ((codeCommand && (modified || /^F\d+$/.test(event.key))) ||
    (modified && (textKeys.has(command?.id ?? '') || (history && inCode && codeLoaded.value && !pending.value))) ||
    (undoing && history))
  const blockSheet = (viewTool.value || maestroTool.value || bookletTool.value) && sheetKeys.test(command?.id ?? '')
  const tabSpace = event.key === ' ' && tabbed && event.target instanceof HTMLElement &&
    event.target.matches('button, a[href], summary')
  if (event.key !== 'Escape' && command && !blockSheet && !typingEntry && !tabSpace &&
      (!textInput || allowedInField)) {
    if (locked && ['file.new', 'file.open', 'file.print', 'help.search'].includes(command.id)) {
      event.preventDefault()
      return
    }
    if (!command.disabled) {
      event.preventDefault()
      if (field && !codeCommand && !busy.value && !history) void commitField(field).then(() => invokeAction(command.id))
      else invokeAction(command.id)
    }
    return
  }
  if (welcome.value) return
  if (event.key === 'Escape' && event.target instanceof HTMLElement) event.target.blur()
  if (event.key === 'Escape') {
    if (bookletOpen.value) { closeBooklet(); event.preventDefault(); return }
    if (maestroTool.value) { maestroTool.value=undefined; event.preventDefault(); return }
    const active =
      mode.value !== 'select' || selectedBar.value || range.value || elements.value.length
    if (locked && !textInput && !active && !keyboardEntry.value) return closeSyllable()
    selectedBar.value = undefined
    leaveKeyboard()
    chooseTool()
    noteChosen.value = false
    return
  }
  if (textInput) return
  if (tabSpace) return
  // Com a Mão ou o Zoom, o teclado não altera a peça. Espaço continua a tocar.
  const onSheet = !inspecting.value && !modern.value && view.value !== 2
  const editing = onSheet && !viewTool.value && !maestroTool.value && !bookletOpen.value && editable.value
  // Focar o código aqui faz a própria tecla cair nele, já no ponto da nota escolhida.
  if (
    keyboardEntry.value &&
    !event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    (event.key.length === 1 || ['Backspace', 'Delete', 'Enter'].includes(event.key))
  )
    return codeEditor.value?.enter()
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

}

function openSearch() {
  closeMenu()
  closeInline()
  searching.value = true
}
/** O painel lateral só existe em Partitura e Dividido. */
function leaveForPanel() {
  if (texting.value || modern.value) view.value = 0
  else if (view.value > 1) view.value = 1
}
function showPanel(value: typeof panel.value) {
  closeBooklet()
  leaveForPanel()
  panel.value = value
  sidebar.value = true
}
function openAppearance() {
  settings.value = undefined
  showPanel('style')
}
const rhythmActions: [Action, string, string][] = [
  ['mora', 'Mora', 'ponto sinal rítmico'],
  ['horizontal', 'Episema H', 'horizontal traço sinal rítmico'],
  ['vertical', 'Episema V', 'vertical ictus sinal rítmico'],
]
const splittable = computed(() => {
  const group = score.value?.groups[syllableTarget.value]
  return !!group && !group.nabc && group.symbols.filter((s) => s.kind === 'note').length > 1
})
function selectSyllable() {
  const own = score.value.groups[currentGroup.value].symbols.filter((s) => s.kind === 'note')
  if (own.length) span(own[0].index, own.at(-1)!.index)
}
async function showAppearanceSection(name: string) {
  showPanel('style')
  setSection(name, true)
  await nextTick()
  appearanceScroll.value?.querySelector('[data-appearance-section="' + name + '"]')
    ?.scrollIntoView({ block: 'start' })
}
async function insertNotes() {
  await showSection('Neumas simples')
  chooseTool('punctum')
}
async function changeNoteShape() {
  if (!activeNote.value || selectedBar.value) return
  leaveKeyboard()
  chooseTool(undefined, true)
  noteChosen.value = true
  await showSection('Neumas simples')
}
function openNabcCatalog() {
  nabcEditing.value = false
  showPanel('nabc')
}
function toggleMaestro() {
  if (maestroOpen.value) {
    maestroOpen.value = false
    maestroTool.value = undefined
    return
  }
  if (![0,1,5].includes(view.value)) view.value = 0
  stop()
  closeInline()
  closeMenu()
  leaveKeyboard()
  chooseTool(undefined,true)
  maestroOpen.value = true
}
const bookletReady = computed(()=>editable.value && !!score.value && !bookletPreparing.value &&
  [0,1].includes(view.value) && !lyricsChanged.value && !translationChanged.value &&
  !starterDraft.value && lockedGroup.value===undefined && !inline.value && !context.value &&
  !textTarget.value && !aboveTarget.value)
function closeBooklet() {
  bookletOpen.value=false
  bookletTool.value=undefined
  bookletSelected.value=undefined
  bookletBefore.value=undefined
}
function openBooklet(tool: BookletTool) {
  if (!bookletReady.value) return
  const same=bookletOpen.value&&bookletTool.value===tool
  chooseTool(undefined,true)
  maestroOpen.value=false
  leaveKeyboard()
  if(same)return
  anchor.value=picked.value=selectedBar.value=undefined
  selectionCleared.value=true
  bookletOpen.value=true
  if(currentBooklet.value.active)bookletTool.value=tool
}
function selectBooklet(id:number) {
  if(!bookletReady.value||!currentBooklet.value.blocks.some(b=>b.id===id))return
  chooseTool(undefined,true)
  maestroOpen.value=false
  leaveKeyboard()
  anchor.value=picked.value=selectedBar.value=undefined
  selectionCleared.value=true
  bookletOpen.value=true
  bookletSelected.value=id
}
function acceptBookletGaps(before:number[]) {
  bookletGaps.value=before
  if(bookletBefore.value!==undefined&&!before.includes(bookletBefore.value))bookletBefore.value=undefined
}
function selectBookletGap(before:number) {
  if(!bookletReady.value||!bookletTool.value||!currentBooklet.value.active||!bookletGaps.value.includes(before))return
  bookletBefore.value=before
  if(bookletTool.value==='image')void nextTick(()=>bookletPanel.value?.pickImage())
}
async function writeBooklet(blocks:BookletBlock[], selectedId?:number) {
  if(!bookletReady.value)return false
  const target=piece.value, document=opened.value
  if(!await saveBooklet(pages.value.map((_,i)=>i===target?blocks:null)))return false
  if(opened.value!==document||piece.value!==target)return false
  bookletTool.value=undefined
  bookletBefore.value=undefined
  bookletSelected.value=selectedId
  return true
}
type NewBlock = Omit<Extract<BookletBlock,{kind:'text'}>,'id'|'before'> |
  Omit<Extract<BookletBlock,{kind:'image'}>,'id'|'before'>
async function addBooklet(content:NewBlock) {
  if(!bookletReady.value||!currentBooklet.value.active||bookletBefore.value===undefined||!bookletGaps.value.includes(bookletBefore.value)||bookletTool.value!==content.kind)return
  const blocks=currentBooklet.value.blocks
  const id=Math.max(0,...blocks.map(b=>b.id))+1
  await writeBooklet([...blocks,{...content,id,before:bookletBefore.value}],id)
}
async function addBookletImage(file:File) {
  if(!bookletReady.value||bookletBefore.value===undefined)return
  const target=score.value, before=bookletBefore.value, document=opened.value
  bookletPreparing.value=true
  let image:Awaited<ReturnType<typeof bookletImage>>
  try{image=await bookletImage(file)}
  catch(error){fail(localize(error instanceof Error?error.message:String(error)));return}
  finally{bookletPreparing.value=false}
  if(score.value!==target||opened.value!==document||bookletBefore.value!==before||!bookletOpen.value)return
  await addBooklet(image)
}
function updateBooklet(id:number,change:{text:string}|{percentage:number}) {
  if(!currentBooklet.value.active)return
  void writeBooklet(currentBooklet.value.blocks.map(b=>b.id===id?{...b,...change}:b),id)
}
function removeBooklet(id:number) {
  if(!currentBooklet.value.active)return
  void writeBooklet(currentBooklet.value.blocks.filter(b=>b.id!==id))
}
watch([opened,piece,view], closeBooklet)
watch(currentBooklet,entry=>{
  if(!entry.active){bookletTool.value=undefined;bookletBefore.value=undefined}
  if(!entry.blocks.some(b=>b.id===bookletSelected.value))bookletSelected.value=undefined
})
const maestroReady = computed(()=>editable.value && !!score.value && !lyricsChanged.value &&
  !translationChanged.value && !starterDraft.value && lockedGroup.value===undefined)
function circleSelection() {
  if (!maestroReady.value) return
  const indices = elementNotes.value.length ? elementNotes.value :
    range.value ? Array.from({length:range.value.last-range.value.first+1},(_,i)=>range.value!.first+i) : [selected.value]
  const marks:MaestroDraft[] = indices.filter(i=>i>=0&&i<notes.value.length).map(note=>({note,color:maestroColor.value,shape:{type:'circle'}}))
  if(marks.length) { maestroVisible.value=true; void maestroChange({type:'add',marks}) }
}
watch(maestroTool,(tool)=>{
  cancelMaestroStroke()
  if(tool) { stop();chooseTool(undefined,true,true);leaveKeyboard();maestroVisible.value=true }
})
watch([opened,piece],()=>{maestroTool.value=undefined;cancelMaestroStroke()})
watch(view,(next)=>{if(![0,1,5].includes(next)){maestroOpen.value=false;maestroTool.value=undefined}})
let maestroStroke: {pointer:number; anchor:NonNullable<ReturnType<typeof noteAnchor>>; points:Point[]; preview:SVGPathElement; color:string} | undefined
function cancelMaestroStroke() {
  maestroStroke?.preview.remove()
  maestroStroke=undefined
  maestroDrawing.value=false
}
onBeforeUnmount(cancelMaestroStroke)
watch(workspace, (element) => element && preparePan(element), { flush: 'post' })
function workspacePress(event:PointerEvent) {
  const tool=maestroOpen.value?maestroTool.value:undefined
  if(!tool) return leaveForSheet(event)
  event.stopPropagation()
  event.preventDefault()
  if(event.button!==0||!maestroReady.value) return
  const svg=(event.target as Element)?.closest?.('svg')
  if(!svg) return
  let nearest:ReturnType<typeof noteAnchor>, dist=Infinity
  for(const node of svg.querySelectorAll<SVGGraphicsElement>('[data-note][data-maestro-unit]')) {
    const anchor=noteAnchor(node)
    if(!anchor) continue
    const pt=anchor.point(event.clientX,event.clientY), d=Math.hypot(...pt)
    if(d<dist){dist=d;nearest=anchor}
  }
  if(!nearest||!Number.isSafeInteger(nearest.note)||dist>(tool==='circle'?260:1600)) return
  const point=nearest.point(event.clientX,event.clientY)
  if(tool==='circle') {
    void maestroChange({type:'add',marks:[{note:nearest.note,color:maestroColor.value,shape:{type:'circle'}}]})
  } else if(tool==='text') {
    if(!maestroText.value.trim())return notify(localize('Escreva o texto da marcação primeiro.'))
    void maestroChange({type:'add',marks:[{note:nearest.note,color:maestroColor.value,shape:{type:'text',text:maestroText.value.trim(),at:point}}]})
  } else {
    cancelMaestroStroke()
    const preview=document.createElementNS('http://www.w3.org/2000/svg','path')
    preview.setAttribute('transform',`translate(${nearest.x} ${nearest.y})`)
    preview.setAttribute('fill','none')
    preview.setAttribute('stroke',maestroColor.value)
    preview.setAttribute('stroke-width',String(nearest.unit*.14))
    preview.setAttribute('stroke-linecap','round')
    preview.setAttribute('pointer-events','none')
    nearest.node.appendChild(preview)
    maestroDrawing.value=true
    maestroStroke={pointer:event.pointerId,anchor:nearest,points:[point],preview,color:maestroColor.value}
    workspace.value?.setPointerCapture(event.pointerId)
  }
}
function moveMaestroStroke(event:PointerEvent) {
  const stroke=maestroStroke
  if(!stroke||stroke.pointer!==event.pointerId)return
  event.stopPropagation()
  const point=stroke.anchor.point(event.clientX,event.clientY), last=stroke.points.at(-1)!
  if(stroke.points.length<2048&&Math.hypot(point[0]-last[0],point[1]-last[1])>=5){
    stroke.points.push(point)
    stroke.preview.setAttribute('d',drawingPath(stroke.points,stroke.anchor.unit))
  }
}
function finishMaestroStroke(event:PointerEvent) {
  const stroke=maestroStroke
  if(!stroke||stroke.pointer!==event.pointerId)return
  event.stopPropagation()
  moveMaestroStroke(event)
  cancelMaestroStroke()
  if(stroke.points.length>=2&&maestroReady.value)void maestroChange({type:'add',marks:[{
    note:stroke.anchor.note,color:stroke.color,shape:{type:'draw',points:stroke.points}
  }]})
}
const menus = computed<Menu[]>(() => {
  const ready = editable.value && !!score.value
  const onSheet = view.value !== 2 && !inspecting.value && !modern.value
  const editing = ready && onSheet && !maestroTool.value
  const locked = pending.value || applying.value
  const needsScore = 'Abra uma partitura editável primeiro.'
  const blockedDocument = locked ? 'Aplique ou corrija o rascunho primeiro.'
    : busy.value ? 'Aguarde a operação atual terminar.'
    : !score.value ? needsScore
    : undefined
  const blockedEditing = blockedDocument ?? (!onSheet ? 'Volte à vista Partitura ou Dividido.' : undefined)
  const needsNote = blockedEditing ?? 'Selecione uma nota na pauta.'
  const noNote = !editing || !activeNote.value
  const noStep = (delta: number) => selectedClef.value ? !editing || !canMoveClef(delta) : noNote
  const noShapeTarget = noNote || !noteChosen.value
  const noGroup = !editing || syllableTarget.value < 0
  const needsGroup = blockedEditing ?? 'Selecione uma sílaba na pauta.'
  const noPassage = noNote || (!!elements.value.length && !range.value && elementNotes.value.length !== 1)
  const noPaste = !editing || !copied.value || !pasteTarget.value
  const joinBlocked = noGroup || syllableTarget.value + 1 >= (score.value?.groups.length ?? 0) ||
    !!score.value?.groups[syllableTarget.value]?.nabc || !!score.value?.groups[syllableTarget.value + 1]?.nabc
  const nabcGroup = pickedNabcTarget.value?.group ?? (activeNote.value ? currentGroup.value : -1)
  const noInsertAfter = !editing || (selectedBar.value ? selectedBar.value.symbol.kind !== 'division' : !activeNote.value)
  const selectedEditorial = bookletSelected.value!==undefined && currentBooklet.value.active
  const noDelete = selectedEditorial ? !bookletReady.value : !editing || (!activeNote.value && !selectedBar.value && !elements.value.length)
  const hiddenNotesReason = blockedEditing ?? 'Ative as notas na aparência da peça.'
  const list: Menu[] = [
    {
      label: 'Arquivo',
      actions: [
        {
          id: 'file.reference', label: 'Abrir referência em PDF ou imagem…',
          anytime: true, searchOnly: true, disabled: busy.value, run: () => load('reference'),
        },
        { id: 'file.new', label: 'Nova partitura', anytime: true, disabled: busy.value, run: newScore },
        { id: 'file.open', label: 'Abrir…', anytime: true, run: () => load() },
        { id: 'file.importMedia', label: 'Copiar de um PDF ou imagem', anytime: true, searchOnly: true, disabled: busy.value, run: () => load('media') },
        {id: 'project.new', label:'Novo projeto…',anytime:true,disabled:busy.value,run:async()=>{
          const before=opened.value
          await blankScore()
          if (before===opened.value) return
          await projectChange({type:'convert'})
          if (project.value) await save('notker', true)
        }},
        {id: 'project.convert', label:'Transformar em projeto',searchOnly:!!project.value,disabled:!editable.value || !!project.value || !score.value,disabledReason: project.value ? 'A peça já faz parte de um projeto.' : blockedEditing ?? needsScore,run:()=>projectChange({type:'convert'})},
        { id: 'project.printAll', label: 'PDF do projeto', searchOnly: true, disabled: !ready || !project.value, disabledReason: locked || busy.value ? blockedEditing : 'Abra ou crie um projeto.', run: () => openPrint(pages.value.map((_, i) => i)) },
        { id: 'project.booklet', label: 'Compor livreto…', keywords: 'texto imagem folheto impressão entre pautas',
          disabled: !ready, disabledReason: blockedEditing ?? needsScore, run: () => openPrint(project.value ? pages.value.map((_,i)=>i) : undefined) },
        // Só os projetos mostram os comandos que dependem de um.
        ...(project.value ? [
        { id: 'project.folio', label: 'Folheto HTML e CSS (experimental)…', keywords: 'experimental folheto livreto html css código prévia pdf',
          disabled: !ready, disabledReason: locked || busy.value ? blockedEditing : 'Abra ou crie um projeto.', run: () => openFile('index.html') },
        ] : []),
        { id: 'file.git', label: 'Histórico e alterações (Git)', keywords: 'git versões branch diff', disabled: !savedPath.value || busy.value, disabledReason: 'Salve a partitura antes de consultar o Git.', run: () => (gitDialog.value = true) },
        {
          id: 'file.gregobase', label: 'Buscar no GregoBase…',
          keywords: 'baixar canto antífona introito gradual kyrie internet',
          anytime: true,
          disabled: !editable.value,
          run: () => (gregobase.value = true),
        },
        {
          id: 'file.home', label: 'Tela inicial',
          keywords: 'voltar início menu inicial fechar partitura recentes boas-vindas',
          disabled: busy.value,
          run: goHome,
        },
        {
          id: 'file.save', label: 'Salvar',
          disabled: busy.value || !pages.value.length,
          separator: true,
          run: () => save(),
        },
        { id: 'file.saveAs', label: 'Salvar como…', disabled: !editable.value || !pages.value.length,
          run: () => save(format.value, true) },
        {
          id: 'file.saveAsGabc', label: project.value ? 'Exportar todos os GABC…' : pages.value.length > 1 ? 'Salvar como pasta de GABCs…' : 'Salvar como GABC…',
          disabled: !editable.value || !pages.value.length,
          run: () => save('gabc', true),
        },
        ...(glySupport
          ? [
              {
                id: 'file.saveAsGly', label: 'Salvar como GLY…',
                disabled: !editable.value,
                run: () => save('gly', true),
              },
            ]
          : []),
        {
          id: 'file.print', label: 'Imprimir ou exportar PDF…',
          keywords: 'vetorial várias peças juntas livreto caderno papel A4 A5',
          disabled: !ready,
          separator: true,
          run: openPrint,
        },
        {
          id: 'file.svg', label: 'Exportar em SVG…',
          disabled: !ready,
          run: () => exportCurrent('svg'),
        },
        {
          id: 'file.png', label: 'Exportar em PNG…',
          disabled: !ready,
          run: () => exportCurrent('png'),
        },
        {
          id: 'file.latex', label: 'Exportar em LaTeX + GABC…',
          disabled: !ready,
          run: () => exportCurrent('latex'),
        },
        {
          id: 'file.gabcCompatible', label: 'Exportar GABC sem macros de cifra…',
          disabled: !ready || !hasChords(score.value),
          run: async () => { if (await prepareOutput('Não foi exportado', true)) await exportCompatible() },
        },
        {
          id: 'file.metadata', label: 'Título e dados da peça…',
          keywords: 'nome autor modo subtítulo metadados cabeçalho',
          disabled: !ready,
          separator: true,
          run: () => {
            const kind = selectedElement.value?.kind
            if (kind === 'title' || kind === 'subtitle' || kind === 'commentary' || kind === 'mode') editHeading(kind)
            else metadata.value = 'data'
          },
        },
        ...recent.value.map((file, i) => ({
          id: 'recent:' + file.path, label: file.name + (file.folder ? ' — ' + file.folder : ''),
          disabled: busy.value,
          anytime: true,
          separator: !i,
          heading: i ? undefined : 'Últimos arquivos abertos',
          keywords: 'recentes últimos arquivos abertos reabrir',
          run: () => openRecent(file.path),
        })),
      ],
    },
    {
      label: 'Editar',
      actions: [
        {
          id: 'edit.undo', label: 'Desfazer',
          disabled: !canUndo.value || !editable.value,
          disabledReason: locked ? 'Aplique ou corrija o rascunho primeiro.' : busy.value ? 'Aguarde a operação atual terminar.' : 'Não há alterações para desfazer.',
          run: () => undo(),
        },
        {
          id: 'edit.redo', label: 'Refazer',
          disabled: !canRedo.value || !editable.value,
          disabledReason: locked ? 'Aplique ou corrija o rascunho primeiro.' : busy.value ? 'Aguarde a operação atual terminar.' : 'Não há alterações para refazer.',
          run: () => undo(true),
        },
        {
          id: 'edit.cut', label: 'Recortar',
          disabled: noPassage,
          disabledReason: blockedEditing ?? 'Selecione notas consecutivas na pauta.',
          separator: true,
          run: () => selectionAction('cut'),
        },
        {
          id: 'edit.copy', label: 'Copiar',
          disabled: noPassage,
          disabledReason: blockedEditing ?? 'Selecione notas consecutivas na pauta.',
          run: () => selectionAction('copy'),
        },
        {
          id: 'edit.paste', label: 'Colar',
          disabled: noPaste,
          disabledReason: blockedEditing ?? (!copied.value ? 'Copie ou recorte notas primeiro.' : 'Selecione uma nota na pauta.'),
          run: () => selectionAction('paste'),
        },
        {
          id: 'edit.duplicate', label: 'Duplicar',
          disabled: noPassage,
          disabledReason: blockedEditing ?? 'Selecione notas consecutivas na pauta.',
          run: () => selectionAction('duplicate'),
        },
        {
          id: 'edit.delete', label: 'Excluir',
          keywords: 'apagar deletar remover nota',
          disabled: noDelete,
          disabledReason: blockedEditing ?? 'Selecione um elemento para excluir.',
          run: () => selectedEditorial ? removeBooklet(bookletSelected.value!) : apply('remove'),
        },
        {
          id: 'edit.eraser', label: 'Borracha',
          keywords: 'apagar remover limpar elemento',
          checked: erasing.value,
          disabled: !editing,
          disabledReason: blockedEditing,
          run: toggleEraser,
        },
        {
          id: 'select.all', label: 'Selecionar tudo',
          disabled: !editing || !notes.value.length || (lockedGroup.value !== undefined && !lockedRange.value),
          disabledReason: blockedEditing ?? 'Insira notas primeiro.',
          run: () => span(lockedRange.value?.first ?? 0, lockedRange.value?.last ?? notes.value.length - 1),
        },
        {
          id: 'select.neume', label: 'Selecionar o neuma',
          disabled: noShapeTarget || !activeNeume.value,
          disabledReason: needsNote,
          run: () => span(activeNeume.value!.first.index, activeNeume.value!.last.index),
        },
        {
          id: 'select.syllable', label: 'Selecionar a sílaba',
          disabled: noNote,
          disabledReason: needsNote,
          run: selectSyllable,
        },
        {
          id: 'note.up', label: 'Subir a altura',
          disabled: noStep(1),
          disabledReason: selectedClef.value ? blockedEditing ?? 'A clave já está no limite da pauta.' : needsNote,
          separator: true,
          run: () => apply('step', 1),
        },
        { id: 'note.down', label: 'Descer a altura', disabled: noStep(-1), disabledReason: selectedClef.value ? blockedEditing ?? 'A clave já está no limite da pauta.' : needsNote, run: () => apply('step', -1) },
        ...([
          ['note.previous', 'Nota anterior', -1, false],
          ['note.next', 'Nota seguinte', 1, false],
          ['select.extendLeft', 'Estender seleção à esquerda', -1, true],
          ['select.extendRight', 'Estender seleção à direita', 1, true],
        ] as const).map(([id, label, delta, extend]) => ({
          id, label, searchOnly: true, disabled: !editing || !notes.value.length,
          run: () => step(delta, extend),
        })),
        { id: 'lyrics.initial', label: 'Editar capitular', searchOnly: true,
          disabled: !editing || initialGroup.value < 0, run: () => {
            const rect = workspace.value?.querySelector('[data-erase="initial"]')?.getBoundingClientRect()
            openText({ role: 'initial', x: rect?.right ?? 100, y: (rect?.bottom ?? 140) + 20 })
          } },
        { id: 'lyrics.inline', label: 'Editar letra na pauta', searchOnly: true,
          disabled: noGroup, run: () => editInline(lockedGroup.value ?? syllableTarget.value) },
        ...([
          ['code.find', 'Localizar no GABC', () => codeEditor.value?.openSearch()],
          ['code.replace', 'Substituir no GABC', () => codeEditor.value?.openSearch(true)],
          ['code.format', 'Formatar GABC', () => codeEditor.value?.formatCode()],
          ['code.nextMatch', 'Próximo resultado no GABC', () => codeEditor.value?.nextMatch()],
          ['code.previousMatch', 'Resultado anterior no GABC', () => codeEditor.value?.nextMatch(true)],
          ['code.apply', 'Aplicar GABC', () => code.apply()],
          ['code.reset', 'Reverter GABC', () => code.reset()],
        ] as const).map(([id, label, run]) => ({ id, label, run, searchOnly: true,
          disabled: !codeLoaded.value || !code.ready.value || (id === 'code.format' && busy.value) })),
        {
          id: 'lyrics.edit', label: 'Editar letra…',
          disabled: noGroup || !fields.value.length,
          disabledReason: needsGroup,
          separator: true,
          run: openLyrics,
        },
        {
          id: 'syllable.annotations', label: 'Anotações da sílaba…',
          disabled: noGroup,
          disabledReason: needsGroup,
          run: () => editAnnotations(lockedGroup.value ?? syllableTarget.value),
        },
        {
          id: 'syllable.open', label: 'Abrir sílaba em uma janela',
          keywords: 'melisma ampliar muitas notas',
          disabled: noGroup || lockedGroup.value !== undefined,
          disabledReason: blockedEditing ?? (lockedGroup.value !== undefined ? 'Feche a janela de melisma primeiro.' : needsGroup),
          run: lockSyllable,
        },
        {
          id: 'syllable.split', label: 'Dividir sílaba…',
          keywords: 'separar',
          disabled: noGroup || !splittable.value,
          disabledReason: noGroup ? needsGroup : 'Escolha uma sílaba com duas ou mais notas e sem NABC.',
          run: () => openSplit(syllableTarget.value),
        },
        {
          id: 'syllable.join', label: 'Unir com a próxima sílaba',
          keywords: 'juntar',
          disabled: joinBlocked,
          disabledReason: noGroup ? needsGroup : 'Escolha uma sílaba seguida de outra, ambas sem NABC.',
          run: () => operate({ type: 'join', group: syllableTarget.value }),
        },
        {
          id: 'note.advanced', label: 'Ajustes avançados da nota…',
          keywords:
            'fusão fundir espaço arco chave polifonia segunda voz sinal coral linha suplementar custos orientação modelo trocar neuma pes clivis torculus porrectus scandicus climacus',
          disabled: !editing || (!activeNote.value && selectedAttachment.value === undefined),
          disabledReason: needsNote,
          run: () => openAdjust(selectedAttachment.value),
        },
        ...rhythmActions.map(([action, label, keywords]) => ({
          id: 'rhythm.' + action, label,
          keywords,
          disabled: noNote,
          disabledReason: needsNote,
          searchOnly: true,
          run: () => editFromPalette(action),
        })),
        ...[...liquescences, ...attachments].map(([sign, label]) => ({
          id: 'mark.' + sign, label,
          keywords: liquescences.some(([s]) => s === sign)
            ? 'liquescência liquescente cephalicus epiphonus'
            : 'marca da nota',
          disabled: noNote,
          disabledReason: needsNote,
          searchOnly: true,
          run: () => markFromPalette(sign),
        })),
        {
          id: 'edit.clean', label: 'Retirar sinais (episemas, ij., asteriscos)…',
          keywords: 'tirar limpar remover apagar retirar sinais episemas epissemas pontos mora ictus tornar como na edição vaticana',
          disabled: !editing,
          disabledReason: blockedEditing,
          separator: true,
          run: () => (cleaning.value = true),
        },
        {
          id: 'settings.general', label: 'Configurações…',
          anytime: true,
          separator: true,
          run: () => openSettings(),
        },
      ],
    },
    {
      label: 'Inserir',
      actions: [
        { id:'booklet.text', label:'Adicionar texto entre pautas', keywords:'livreto rubrica texto livre', disabled:!bookletReady.value,
          disabledReason:blockedEditing??'Conclua a edição atual primeiro.', checked:bookletTool.value==='text', run:()=>openBooklet('text') },
        { id:'booklet.image', label:'Adicionar imagem entre pautas', keywords:'livreto foto ilustração', disabled:!bookletReady.value,
          disabledReason:blockedEditing??'Conclua a edição atual primeiro.', checked:bookletTool.value==='image', run:()=>openBooklet('image') },

        {
          id: 'note.insertAfter', label: 'Nota depois da selecionada',
          disabled: noInsertAfter,
          disabledReason: blockedEditing ?? 'Selecione uma nota ou uma barra de divisão.',
          run: () => apply('insert'),
        },
        {
          id: 'notation.keyboard', label: 'Entrada por teclado',
          disabled: !editing && !keyboardEntry.value,
          disabledReason: blockedEditing,
          checked: keyboardEntry.value,
          run: toggleKeyboard,
        },
        {
          id: 'notation.break', label: 'Quebra de linha depois da sílaba',
          keywords: 'nova pauta sistema',
          disabled: !editing || selectionCleared.value || (!selectedBar.value && noGroup) || !lineBreak.value || lockedGroup.value !== undefined,
          disabledReason: blockedEditing ?? (lockedGroup.value !== undefined ? 'Feche a janela de melisma primeiro.' : noGroup && !selectedBar.value ? needsGroup : 'Não há música depois desta sílaba para começar outra linha.'),
          checked: lineBreak.value?.ordinal !== undefined,
          separator: true,
          run: () => toggleBreak(),
        },
        {
          id: 'lyrics.chord', label: 'Inserir ou editar cifra…',
          keywords: 'acorde harmonia cifra chord',
          disabled: !ready || inspecting.value || view.value === 2 || !!maestroTool.value ||
            !score.value?.groups[syllableTarget.value]?.symbols.some(s=>s.kind==='note'),
          disabledReason: needsGroup,
          run: () => {
            const group = syllableTarget.value
            const target = elements.value.length === 1 ? readEraseKey(elements.value[0]) : undefined
            const index = target?.kind === 'chordNote' || target?.kind === 'aboveNote'
              ? target.index
              : aboveIndex(score.value.groups[group], activeNote.value?.index)
            editAbove(group, index, true)
          },
        },
        {
          id: 'lyrics.above', label: 'Texto acima da pauta…',
          keywords: 'schola todos solo rubrica',
          disabled: noGroup,
          disabledReason: needsGroup,
          run: () => {
            const target = selectedElement.value
            editAbove(syllableTarget.value, target?.kind === 'aboveNote' ? target.index : undefined)
          },
        },
        {
          id: 'lyrics.aboveMode', label: 'Vários textos acima da pauta',
          disabled: !editing || !notes.value.length,
          disabledReason: blockedEditing ?? 'Insira notas primeiro.',
          checked: writing.value,
          run: () => (writing.value ? chooseTool() : chooseMode('above')),
        },
        {
          id: 'lyrics.translate', label: 'Tradução da peça…',
          keywords: 'traduzir português',
          disabled: !editing || !notes.value.length,
          disabledReason: blockedEditing ?? 'Insira notas primeiro.',
          run: () => translate(syllableTarget.value >= 0 ? syllableTarget.value : currentGroup.value),
        },
        {
          id: 'lyrics.comment', label: 'Comentário na sílaba…',
          disabled: noGroup,
          disabledReason: needsGroup,
          run: () => editComment(syllableTarget.value),
        },
        {
          id: 'nabc.insert', label: 'Neumas NABC…',
          disabled: !ready || inspecting.value,
          disabledReason: blockedEditing ?? needsScore,
          keywords: 'são galo laon notação antiga adiastemática',
          run: openNabcCatalog,
        },
        {
          id: 'nabc.edit', label: 'Editar neuma NABC…',
          keywords: 'transcrição são galo laon letras significativas alinhamento',
          disabled: !editing || !score.value?.groups[nabcGroup]?.nabc,
          disabledReason: blockedEditing ?? 'Selecione uma nota de uma sílaba com NABC ou um neuma NABC.',
          searchOnly: true,
          run: editSelectedNabc,
        },
        { id: 'notation.insert', label: 'Inserir notas', checked: editing && !!tool.value && Object.hasOwn(simpleShapes, tool.value), keywords: 'escrever nota punctum', searchOnly: true, disabled: !editing || !engraving.value.notes, disabledReason: hiddenNotesReason, run: insertNotes },
        { id: 'notation.shape', label: 'Mudar forma', checked: !noShapeTarget && mode.value === 'select' && engraving.value.notes, keywords: 'substituir nota virga', searchOnly: true, disabled: noShapeTarget || !engraving.value.notes, disabledReason: !engraving.value.notes ? hiddenNotesReason : needsNote, run: changeNoteShape },
        { id: 'notation.figures', label: 'Neumas compostos', keywords: 'pes clivis torculus porrectus scandicus climacus modelos', searchOnly: true, disabled: noShapeTarget, disabledReason: blockedEditing ?? 'Selecione uma nota para montar o neuma.', run: () => openAdjust(undefined, true) },
        ...paletteCommands.map(([id, label]) => ({ id, label, searchOnly: true, disabled: !editing || !engraving.value.notes, disabledReason: hiddenNotesReason, run: () => showSection(label) })),
        ...(Object.keys(tools) as Tool[]).map((id) => ({
          id: 'tool.' + id, label: { ...tools, ...shapeLabels }[id],
          disabled: !editing || !engraving.value.notes,
          disabledReason: hiddenNotesReason,
          checked: tool.value === id,
          searchOnly: true,
          run: () => chooseTool(id),
        })),
      ],
    },
    {
      label: 'Exibir',
      actions: [
        { id: 'interface.beginner', label: 'Interface iniciante', anytime: true, checked: preferences.value.interfaceProfile === 'beginner', run: () => chooseProfile('beginner') },
        { id: 'interface.advanced', label: 'Interface avançada', anytime: true, checked: preferences.value.interfaceProfile === 'advanced', run: () => chooseProfile('advanced') },
        { id: 'maestro.panel', label: 'Marcações do maestro', checked: maestroOpen.value, disabled: !ready, run: toggleMaestro },
        { id: 'interface.toolbar', label: 'Mostrar ferramentas', checked: !preferences.value.toolbarCollapsed, run: () => collapseToolbar(!preferences.value.toolbarCollapsed) },
        ...appearanceCommands.map(([id, label]) => ({ id, label: id === 'appearance.nabc' ? 'Duplex e Triplex' : label, searchOnly: true, disabled: !ready || inspecting.value || locked, disabledReason: blockedEditing ?? needsScore, run: () => showAppearanceSection(label) })),
        { id: 'nabc.review', label: 'Revisar campos NABC', searchOnly: true, disabled: !ready || !issues.value.length, disabledReason: locked || busy.value || !score.value ? blockedEditing : 'Não há campos sem desenho.', run: reviewNabc },
        {id: 'settings.language', label:'Idioma · English · Italiano',anytime:true,run:()=>openSettings()},
        {id: 'nabc.catalog', label:'Neumas…',anytime:true,run:()=>neumesOpen.value=true},
        {id: 'view.staffLetters', label:'Letras GABC na pauta',checked:preferences.value.staffLetters,run:()=>preferences.value={...preferences.value,staffLetters:!preferences.value.staffLetters}},
        ...viewMenu.map(([i, item]) => ({
          id: 'view.' + ['score', 'split', 'code', 'inspect', 'text', 'modern'][i], label: item.label,
          keywords: item.keywords,
          checked: view.value === i,
          disabled: locked && i !== 1 && i !== 2,
          run: () => (view.value = i),
        })),
        {
          id: 'view.sidebar', label: 'Painel lateral',
          checked: sidebar.value,
          disabled: inspecting.value || texting.value || modern.value || view.value === 2,
          separator: true,
          run: () => (sidebar.value = !sidebar.value),
        },
        { id: 'view.palettes', label: 'Paletas', disabled: inspecting.value, run: () => showPanel('notes') },
        { id: 'view.appearance', label: 'Aparência…', keywords: 'estilo fonte cor tamanho margem capitular livretos do vaticano', disabled: inspecting.value, disabledReason: blockedEditing, run: () => showPanel('style') },
        {
          id: 'view.reference', label: 'Referência (PDF ou imagem)',
          keywords: 'copiar de um livro foto escaneado ao lado',
          checked: reference.value,
          run: () => (reference.value = !reference.value),
        },
        {
          id: 'view.select', label: 'Selecionar',
          checked: mode.value === 'select',
          disabled: !onSheet,
          separator: true,
          run: () => chooseMode('select'),
        },
        {
          id: 'view.hand', label: 'Mão',
          checked: mode.value === 'hand',
          disabled: !onSheet,
          run: () => chooseMode('hand'),
        },
        {
          id: 'view.zoom', label: 'Zoom',
          checked: mode.value === 'zoom',
          disabled: !onSheet,
          run: () => chooseMode('zoom'),
        },
        {
          id: 'view.zoomIn', label: 'Aumentar zoom',
          disabled: view.value === 2,
          separator: true,
          run: () => zoomBy(10),
        },
        {
          id: 'view.zoomOut', label: 'Diminuir zoom',
          disabled: view.value === 2,
          run: () => zoomBy(-10),
        },
        {
          id: 'view.zoomReset', label: 'Zoom em 100%',
          disabled: view.value === 2,
          run: resetZoom,
        },
        { id: 'view.fit', label: 'Ajustar à largura', disabled: view.value === 2, run: fit },
        ...(Object.keys(themes) as Theme[]).map((id) => ({
          id: 'theme.' + id, label: localize('Tema')+' '+localize(themes[id]),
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
        ...(rhythmicInterpretationReady ? [{id: 'play.rhythm', label:'Interpretação rítmica',checked:preferences.value.rhythm,run:()=>preferences.value={...preferences.value,rhythm:!preferences.value.rhythm}}] : []),
        ...(enhancedPlaybackReady ? [{
          id: 'play.chords', label: 'Tocar cifras',
          checked: canPlayChords.value && preferences.value.playChords,
          disabled: !canPlayChords.value,
          disabledReason: 'Nenhuma cifra reproduzível nesta peça.',
          keywords: 'Acompanhamento de órgão',
          run: () => preferences.value = { ...preferences.value, playChords: !preferences.value.playChords },
        }] : []),
        {
          id: 'play.toggle', label: playing.value ? 'Pausar' : 'Reproduzir', keywords: 'reproduzir pausar',
          disabled: !notes.value.length,
          disabledReason: 'Insira notas primeiro.',
          run: togglePlayback,
        },
        { id: 'play.start', label: 'Voltar ao início', disabled: !notes.value.length, disabledReason: 'Insira notas primeiro.', run: goToStart },
        {
          id: 'play.resetPitch', label: 'Voltar à altura original',
          disabled: !modernOptions.value.transpose,
          disabledReason: 'A reprodução já está na altura original.',
          run: () => setTranspose(0),
        },
      ],
    },
    {
      label: 'Ajuda',
      actions: [
        { id: 'help.search', label: 'Buscar ações…', anytime: true, run: openSearch },
        { id: 'help.tutorial', label: 'Tutorial', separator: true, anytime: true, run: () => (guide.value = 'tutorial') },
        { id: 'help.manual', label: 'Manual', anytime: true, run: () => (guide.value = 'manual') },
        { id: 'help.example', label: 'Partitura de exemplo', anytime: true, run: () => load('example') },
        { id: 'help.tour', label: 'Tour pela janela', anytime: true, run: startTour },
        { id: 'help.how', label: 'Como fazer', anytime: true, run: () => (help.value = true) },
        { id: 'settings.shortcuts', label: 'Configurar atalhos…', searchOnly: true, anytime: true, run: () => openSettings('shortcuts') },
        {
          id: 'settings.reset', label: 'Apagar a memória do Notker…',
          keywords: 'resetar restaurar padrão fábrica configurações zerar',
          searchOnly: true,
          anytime: true,
          run: () => openSettings('memory'),
        },
        { id: 'settings.styles', label: 'Configurar estilos…', searchOnly: true, anytime: true, run: () => openSettings('styles') },
        {
          id: 'help.feedback', label: 'Enviar sugestão ou problema…',
          separator: true,
          anytime: true,
          run: () => (feedback.value = 'suggestion'),
        },
        { id: 'help.about', label: 'Sobre o Notker', anytime: true, run: () => (about.value = true) },
        { id: 'help.updates', label: 'Verificar atualizações…', anytime: true, run: openUpdates },
      ],
    },
  ]
  return list.map((menu) => ({
    label: localize(menu.label),
    actions: menu.actions.map((a) => ({
      ...a,
      shortcut: shortcuts.value[a.id] || undefined,
      label: localize(a.label),
      heading: a.heading && localize(a.heading),
      disabled: a.disabled || (welcome.value && !a.anytime),
      keywords: [a.keywords, localize(a.keywords ?? '')].filter(Boolean).join(' '),
      disabledReason: welcome.value && !a.anytime ? localize('Abra uma partitura primeiro.') : a.disabled ? localize(a.disabledReason ?? blockedDocument ?? 'Indisponível nesta seleção ou vista.') : undefined,
    })),
  }))
})
const actionsById = computed(() => indexActions(menus.value))
const resolvedToolbar = computed(() => resolveToolbar(actionsById.value))
function shortcutTitle(label: string, id: string) {
  const key = shortcuts.value[id]
  return localize(label) + (key ? ' (' + key + ')' : '')
}
function invokeAction(id: string) {
  const action = actionsById.value.get(id)
  if (action) runAction(action)
}
// O WebKit tenta navegar até o arquivo mesmo fora das áreas de edição.
// Arrastos internos (notas, ferramentas e peças) continuam com seus próprios eventos.
function preventFileNavigation(event: DragEvent) {
  if (!event.dataTransfer?.types.includes('Files')) return
  event.preventDefault()
  event.stopImmediatePropagation() // um arquivo externo não deve acionar a paleta ou a árvore.
  if (event.type !== 'drop') return
  // WebView2 precisa do HTML5 para arrastos internos. O File não expõe o caminho
  // original; abrir uma cópia editável evita adivinhar um destino de gravação.
  const windows = /Windows/i.test(typeof navigator === 'undefined' ? '' : navigator.userAgent)
  const files = Array.from(event.dataTransfer.files ?? [])
  if (!files.length) return
  if (files.length !== 1) { fail(localize('Solte um arquivo por vez.')); return }
  const openCopy = () => {
    if (!canOpenIncoming.value) {
      fail(localize('Conclua ou feche a janela atual antes de soltar um arquivo.'))
      return
    }
    void openDroppedCopy(files[0])
  }
  if (windows) return openCopy()
  // Se a WebView entregou o File apesar de o handler nativo estar ativo,
  // aguarde o evento de caminho. Sem ele, ainda podemos recuperar uma cópia.
  clearTimeout(fallbackDropTimer)
  if (Date.now() - latestNativeFile < 300) return
  fallbackDropTimer = setTimeout(openCopy, 250)
}
onBeforeUnmount(() => {
  clearTimeout(fallbackDropTimer)
  window.removeEventListener('dragover', preventFileNavigation, true)
  window.removeEventListener('drop', preventFileNavigation, true)
  window.removeEventListener('keydown', keydown)
  for (const type of ['keydown', 'pointerdown']) window.removeEventListener(type, trackFocus, true)
  window.removeEventListener('contextmenu', nativeMenu)
})
onMounted(() => {
  window.addEventListener('dragover', preventFileNavigation, true)
  window.addEventListener('drop', preventFileNavigation, true)
  window.addEventListener('keydown', keydown)
  for (const type of ['keydown', 'pointerdown']) window.addEventListener(type, trackFocus, true)
  window.addEventListener('contextmenu', nativeMenu)
  getCurrentWindow().onCloseRequested(async (event) => {
    event.preventDefault()
    if (autoSaving.value) await idle()
    await styles.flush()
    if (
      !busy.value &&
      (await confirmDiscard(
        !!inline.value ||
          !!context.value ||
          !!textTarget.value ||
          !!metadata.value ||
          commentGroup.value !== undefined ||
          !!aboveTarget.value ||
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
  <div v-if="scanning" class="overlay sc-backdrop">
    <section v-dialog class="sc-dialog" role="dialog" aria-modal="true" aria-labelledby="omr-title">
      <h2 id="omr-title" class="sc-dialog__title">{{ localize('Reconhecimento de partitura · Beta') }}</h2>
      <p class="sc-dialog__body">
        {{ t('Este arquivo não traz o GABC. O Notker está lendo a notação quadrada. Confira as notas e a letra com o original ao lado.') }}
      </p>
      <p class="sc-dialog__body" role="status">
        <template v-if="scanning.cancelled">{{ localize('Cancelando após esta página…') }}</template>
        <template v-else-if="scanning.total">{{ t('Página') }} {{ scanning.page }} de {{ scanning.total }}</template>
        <template v-else>{{ localize('Preparando a leitura…') }}</template>
      </p>
      <div class="sc-dialog__actions">
        <button class="sc-btn" :disabled="scanning.cancelled" @click="scanning.cancelled = true">
          {{ localize('Cancelar') }}
        </button>
      </div>
    </section>
  </div>
  <div v-else-if="recovery" class="overlay sc-backdrop">
    <section v-dialog
      class="sc-dialog"
      role="dialog"
      aria-labelledby="recovery-title"
      aria-modal="true"
    >
      <h2 id="recovery-title" class="sc-dialog__title">{{ localize('Recuperar trabalho não salvo?') }}</h2>
      <p class="sc-dialog__body">
        <span class="sc-serif">{{ recovery.name }}</span> ·
        {{ new Date(recovery.time).toLocaleString('pt-BR') }}
      </p>
      <p class="sc-dialog__body">
        {{ discarding ? t('A cópia será apagada e não poderá ser recuperada.') : '' }}
        {{ t('O arquivo original não foi alterado.') }}
        {{ recovery.draft !== null ? t('A cópia também contém um rascunho GABC.') : '' }}
      </p>
      <p v-if="notice" class="alert" role="alert">{{ notice }}</p>
      <div class="sc-dialog__actions">
        <button
          v-if="discarding"
          class="sc-btn sc-btn--danger"
          :disabled="busy"
          @click="declineRecovery"
        >
          {{ localize('Descartar de vez') }}
        </button>
        <button v-else class="sc-btn sc-btn--danger" :disabled="busy" @click="discarding = true">
          {{ localize('Descartar cópia…') }}
        </button>
        <span class="sc-spacer" />
        <button v-if="discarding" class="sc-btn sc-btn--elevated" @click="discarding = false">
          {{ localize('Voltar') }}
        </button>
        <button v-else class="sc-btn sc-btn--filled" :disabled="busy" @click="recover">
          {{ localize('Recuperar') }}
        </button>
      </div>
    </section>
  </div>
  <FirstRun v-if="firstRunVisible" :preferences="preferences" :theme="theme" @theme="chooseTheme" @complete="finishFirstRun" />
  <NeumesDialog v-if="neumesOpen" @close="neumesOpen=false"/>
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
    :menus="menus"
    @update:shortcuts="saveShortcuts"
    @theme="chooseTheme"
    @appearance="openAppearance"
    @reset="resetAll"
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
  <AbovePopover
    v-if="aboveTarget && score?.groups[aboveTarget.group]"
    :key="aboveTarget.group + ':' + aboveTarget.note + ':' + aboveTarget.chord"
    :source="aboveSource"
    :chord-mode="!!aboveTarget.chord"
    :complex="!aboveTarget.chord && aboveTarget.note === undefined && complexAbove(score.groups[aboveTarget.group].lyric)"
    :suggestions="aboveSuggestions"
    :last="lastAbove"
    :base="baseInk('above')"
    :x="aboveTarget.x"
    :y="aboveTarget.y"
    :busy="busy"
    :notice="notice"
    @close="aboveTarget = undefined"
    @save="saveAbove"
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
  <TourGuide v-if="tour" @tab="tourTab = $event" @close="endTour" />
  <CommandPalette v-if="searching" :menus="menus" @close="searching = false" />
  <header class="app-head" :inert="printing || modal">
    <div class="sc-menubar">
      <button
        class="home"
        :aria-label="localize('Tela inicial')"
        :title="welcome ? 'Notker' : t('Voltar à tela inicial')"
        :disabled="welcome || busy"
        @click="goHome"
      >
        <img class="sc-menubar__brand" src="./logo.svg" alt="" />
      </button>
      <MenuBar :menus="menus" />
      <div v-if="editorOpen" class="sc-menubar__title" :title="name + ' · ' + format.toUpperCase()">
        <span class="sc-serif">{{ name }}</span>
        <span v-if="preferences.autoSave && autoSaveBlocked" class="sc-menubar__state" role="status"
          data-autosave-state="paused" :title="autoSaveBlocked" :aria-label="autoSaveBlocked">{{ localize('— Salvamento automático pausado') }}</span>
        <span v-else-if="autoSaving" class="sc-menubar__state" role="status" data-autosave-state="saving">{{ localize('— Salvando…') }}</span>
        <span v-else-if="dirty" class="sc-menubar__state">{{ localize('— Editado') }}</span>
        <span v-else-if="preferences.autoSave && autoSaved" class="sc-menubar__state" role="status"
          data-autosave-state="saved">{{ localize('— Salvo automaticamente') }}</span>
      </div>
      <span
        v-if="recording"
        class="recording"
        :title="localize('Cliques, teclas e partitura estão sendo registrados')"
        >{{ t('● Gravando teste') }}</span
      >
      <div v-if="showUpdateBanner && availableUpdate" class="update-banner" data-update-banner>
        <span class="sr-only" role="status">{{ localize('Nova versão disponível') }} · Notker {{ availableUpdate.version }}</span>
        <button class="sc-btn sc-btn--tonal" data-action-id="help.updates" :title="localize('Ver atualização')" @click="invokeAction('help.updates')">
          <Download /><span>{{ localize('Nova versão disponível') }} · Notker {{ availableUpdate.version }}</span>
        </button>
        <button class="sc-btn sc-btn--icon" :aria-label="localize('Ocultar aviso de atualização')" :title="localize('Ocultar aviso de atualização')" data-update-dismiss @click="dismissUpdateBanner"><X /></button>
      </div>
    </div>
    <div v-if="editorOpen" class="sc-toolbar">
      <div class="sc-seg views" data-tour="views" role="tablist" :aria-label="localize('Vista')">
        <button
          v-for="[i, item] in viewTabs"
          :key="item.label"
          role="tab"
          :aria-selected="view === i"
          :aria-label="item.label"
          :disabled="(pending || applying) && i !== 1 && i !== 2"
          @click="view = i"
          :title="localize(item.hint ?? item.label)"
        >
          <component :is="item.icon" /><span>{{ localize(item.label) }}</span>
        </button>
      </div>
      <button
        class="sc-btn sc-btn--icon"
        :aria-label="localize('Referência')"
        :title="localize('Referência: copiar de um PDF ou imagem ao lado da pauta')"
        data-tour="reference"
        :aria-pressed="reference"
        data-action-id="view.reference" @click="invokeAction('view.reference')"
      >
        <BookImage />
      </button>
      <select
        v-if="pages.length > 1 && !project"
        v-model.number="piece"
        class="sc-select piece"
        :disabled="!editable || lyricsChanged || translationChanged"
        :title="lyricsChanged || translationChanged ? t('Corrija antes a letra ou a tradução: há texto com erro ou que não coube') : undefined"
        :aria-label="localize('Peça')"
      >
        <option v-for="(p, i) in pages" :key="i" :value="i">{{ i + 1 }} · {{ p.title }}</option>
      </select>
      <span class="sc-toolbar__sep" />
      <button
        class="sc-btn sc-btn--icon"
        :aria-label="localize('Desfazer')"
        :title="shortcutTitle('Desfazer', 'edit.undo')"
        :disabled="!canUndo || !editable"
        data-action-id="edit.undo" @click="invokeAction('edit.undo')"
      >
        <Undo2 />
      </button>
      <button
        class="sc-btn sc-btn--icon"
        :aria-label="localize('Refazer')"
        :title="shortcutTitle('Refazer', 'edit.redo')"
        :disabled="!canRedo || !editable"
        data-action-id="edit.redo" @click="invokeAction('edit.redo')"
      >
        <Redo2 />
      </button>
      <button
        class="sc-btn sc-btn--icon"
        data-tour="search"
        :aria-label="localize('Buscar ações')"
        :title="shortcutTitle('Buscar ações', 'help.search')"
        data-action-id="help.search" @click="invokeAction('help.search')"
      >
        <Search />
      </button>
      <template v-if="view !== 2 && !inspecting && !modern">
        <span class="sc-toolbar__sep" />
        <Teleport :to="docked ? '#syllable-actions' : 'body'" :disabled="!docked">
          <button
            class="sc-btn sc-btn--icon"
            :aria-label="localize('Entrada por teclado')"
            data-tour="keyboard"
            :aria-pressed="keyboardEntry"
            :disabled="!editable && !keyboardEntry"
            :title="shortcutTitle('Escrever em GABC pelo teclado', 'notation.keyboard')"
            @click="toggleKeyboard"
          >
            <Keyboard />
          </button>
          <button
            v-if="docked"
            class="sc-btn sc-btn--icon"
            :aria-label="localize('Editar texto')"
            :title="shortcutTitle('Editar texto', 'lyrics.edit')"
            aria-haspopup="dialog"
            @click="openLyrics"
            :disabled="!editable || !fields.length"
          >
            <LyricIcon />
          </button>
          <div class="sc-seg" role="group" :aria-label="localize('Ferramentas')" data-tour="tools">
            <button
              class="is-icon"
              :aria-label="localize('Selecionar')"
              :aria-pressed="mode === 'select' && !keyboardEntry"
              :title="localize('Selecionar: clique em um elemento ou arraste um retângulo; Ctrl e Shift + clique juntam outros (Esc)')"
              data-action-id="view.select" @click="invokeAction('view.select')"
            >
              <MousePointer2 />
            </button>
            <button
              class="is-icon"
              :aria-label="localize('Mão')"
              :aria-pressed="mode === 'hand'"
              :title="shortcutTitle('Mão: só mover e ver a partitura, sem alterar nada', 'view.hand')"
              data-action-id="view.hand" @click="invokeAction('view.hand')"
            >
              <Hand />
            </button>
            <button
              class="is-icon"
              aria-label="Zoom"
              :aria-pressed="mode === 'zoom'"
              :title="localize('Zoom: clique para ampliar ou arraste sobre um trecho (Shift afasta)')"
              data-action-id="view.zoom" @click="invokeAction('view.zoom')"
            >
              <ZoomIn />
            </button>
            <button
              class="is-icon"
              data-tour="insert"
              :aria-label="localize('Inserir')"
              :aria-pressed="mode === 'insert'"
              :disabled="!editable || !engraving.notes"
              :title="t('Modo de inserção: cada clique na pauta põe ') + tools[tool ?? lastTool]"
              @click="chooseMode('insert')"
            >
              <InsertIcon />
            </button>
            <button
              class="is-icon"
              data-tour="eraser"
              :aria-label="localize('Borracha')"
              :aria-pressed="erasing"
              :disabled="!editable"
              :title="localize('Borracha: clique em qualquer elemento da folha para apagar (Esc sai)')"
              @click="toggleEraser"
            >
              <Eraser />
            </button>
          </div>
        </Teleport>
      </template>
      <span class="sc-toolbar__spacer" />
      <label
        class="first-note"
        :title="t('Transpor pela primeira nota · ') + transposeLabel(modernOptions.transpose)"
      >
        <span>{{ localize('Tom') }}</span>
        <select
          class="sc-select"
          :aria-label="localize('Primeira nota')"
          :disabled="!notes.length"
          :value="modernOptions.transpose"
          @change="setTranspose(Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-if="!notes.length" :value="modernOptions.transpose">—</option>
          <option v-for="item in firstNotes" :key="item.transpose" :value="item.transpose">
            {{ localize(item.label) }}
          </option>
        </select>
      </label>
      <label class="tempo" :title="localize('Andamento em batidas por minuto')"
        ><input
          class="sc-input"
          type="number"
          min="30"
          max="240"
          :aria-label="localize('Andamento')"
          :value="tempo"
          @change="updateTempo"
        />{{ localize('BPM') }}</label
      >
      <button
        class="sc-btn sc-btn--icon to-start"
        :aria-label="localize('Voltar ao início')"
        :title="localize('Voltar ao início')"
        data-action-id="play.start" @click="invokeAction('play.start')"
        :disabled="!notes.length"
      >
        <SkipBack />
      </button>
      <button
        v-if="enhancedPlaybackReady && canPlayChords"
        :class="['sc-btn', preferences.playChords && 'sc-btn--tonal']"
        :aria-label="localize('Tocar cifras')"
        :aria-pressed="preferences.playChords"
        :title="localize('Tocar cifras')"
        data-action-id="play.chords" @click="invokeAction('play.chords')"
      >
        <Piano /><span class="play-label">{{ localize('Cifras') }}</span>
      </button>
      <label v-if="enhancedPlaybackReady && canPlayChords" class="chord-volume" :title="localize('Volume do acompanhamento')">
        <input type="range" min="0" max="200" step="5"
          :aria-label="localize('Volume do acompanhamento')"
          :aria-valuetext="preferences.chordVolume + '%'"
          :value="preferences.chordVolume"
          :disabled="!preferences.playChords"
          @input="preferences = { ...preferences, chordVolume: clampChordVolume(Number(($event.target as HTMLInputElement).value)) }" />
        <span>{{ preferences.chordVolume }}%</span>
      </label>
      <button
        class="sc-btn sc-btn--filled"
        data-tour="play"
        :aria-label="playing ? 'Pausar' : 'Reproduzir'"
        :title="playing ? 'Pausar (Espaço)' : 'Reproduzir (Espaço)'"
        data-action-id="play.toggle" @click="invokeAction('play.toggle')"
        :disabled="!notes.length"
      >
        <component :is="playing ? Pause : Play" /><span class="play-label">{{ playing ? 'Pausar' : 'Reproduzir' }}</span>
      </button>
    </div>
    <ContextToolbar v-if="editorOpen && !printing && !docked" :tabs="resolvedToolbar"
      :active="tourTab ?? toolbarTab" :collapsed="preferences.toolbarCollapsed && !tourToolbar"
      :profile="preferences.interfaceProfile" :project="!!project"
      @tab="chooseToolbarTab" @collapse="collapseToolbar" />
</header>

  <main v-if="welcome" class="sc-workspace" :inert="modal">
    <WelcomeScreen
      :recent="recent"
      :display-name="preferences.displayName"
      :busy="busy"
      :notice="notice || recoveryWarning"
      :error="failed"
      :invite="invite"
      :actions="actionsById"
      @action="invokeAction"
      @skip-tour="endTour"
      @dismiss="dismiss"
      @report="feedback = 'problem'"
    />
    <GuidePanel v-if="guide" v-model="guide" @close="guide = undefined" />
  </main>
  <main v-else-if="editorOpen" class="sc-workspace" :inert="printing || modal">
    <ProjectPanel v-if="project && !leftTaken && !paletteShown" v-bind="projectProps" v-on="projectEvents" />
    <SplitHandle v-if="folioFiles.file.value" side="left" />
    <FolioWorkspace v-if="folioFiles.file.value && project" ref="folioWorkspace" :files="folioFiles" :view="view" :scores="pages" :image="shownImage" @close-image="pickedImage = undefined" />
    <div v-show="!folioFiles.file.value" class="score-area" :class="{ covered: shownImage }">
    <TextPanel
      v-if="texting && score"
      :key="opened + ':' + piece"
      ref="textPanel"
      v-model:lyrics="lyrics"
      v-model:translation="translation"
      v-model:show-title="engraving.title"
      :score="shownScore"
      :invalid-lyric="lyricsDraft?.invalid"
      :disabled="pending"
      :shortcut="stripShortcut"
      @caret="followSyllable"
      @save="saveTexts"
      @heading="savePanelHeading"
      @data="metadata = 'data'"
    />
    <BookletPanel v-if="bookletOpen" ref="bookletPanel" :key="opened+':'+piece"
      :blocks="currentBooklet.blocks" :active="currentBooklet.active" :ready="bookletReady"
      :is-project="!!project" :tool="bookletTool" :before="bookletBefore" :selected="bookletSelected" :has-gaps="bookletGaps.length>0" :missing="bookletMissing" :preparing="bookletPreparing"
      @close="closeBooklet" @tool="kind=>invokeAction('booklet.'+kind)" @select="selectBooklet"
      @add-text="text=>addBooklet({kind:'text',text})" @add-image="addBookletImage"
      @update="updateBooklet" @remove="removeBooklet" @clear="writeBooklet([])" />
    <MaestroPanel v-else-if="maestroOpen" :key="opened+':'+piece" :marks="currentMaestro" :ready="maestroReady" :selected="selected"
      v-model:tool="maestroTool" v-model:color="maestroColor" v-model:text="maestroText" v-model:visible="maestroVisible" v-model:output="maestroOutput"
      @close="toggleMaestro" @circles="circleSelection" @select="move"
      @update="(index,mark)=>maestroChange({type:'update',index,mark})" @remove="index=>maestroChange({type:'remove',index})" />
    <aside v-else-if="inspecting" id="inspector" class="sc-panel"></aside>
    <Teleport v-else-if="view !== 2 && !modern && (!texting || docked)" :to="docked ? '#syllable-panel' : 'body'" :disabled="!docked">
      <aside v-if="!sidebar" class="sc-panel rail" :aria-label="localize('Painel lateral')" data-tour="panel">
        <button
          class="sc-btn sc-btn--icon"
          :aria-label="localize('Abrir painel')"
          :title="localize('Abrir painel')"
          aria-expanded="false"
          @click="sidebar = true"
        >
          <PanelLeftOpen />
        </button>
        <hr />
        <!-- As mesmas abas do painel, na mesma ordem; a marcada é a que abre. -->
        <button
          v-if="project"
          class="sc-btn sc-btn--icon"
          :aria-pressed="panel === 'project'"
          :aria-label="localize('Projeto')"
          :title="localize('Projeto')"
          @click="showPanel('project')"
        >
          <Library />
        </button>
        <button
          class="sc-btn sc-btn--icon"
          :aria-pressed="panel === 'notes'"
          :aria-label="localize('Paletas')"
          :title="localize('Paletas')"
          @click="showPanel('notes')"
        >
          <LayoutGrid />
        </button>
        <button
          class="sc-btn sc-btn--icon"
          :aria-pressed="panel === 'nabc'"
          :aria-label="localize('Neumas NABC')"
          :title="localize('Neumas NABC')"
          @click="showPanel('nabc')"
        >
          <PorrectusIcon />
        </button>
        <button
          class="sc-btn sc-btn--icon"
          :aria-pressed="panel === 'style'"
          :aria-label="localize('Aparência')"
          :title="localize('Aparência')"
          @click="showPanel('style')"
        >
          <PaletteIcon />
        </button>
        <template v-if="panel === 'notes'">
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
        </template>
      </aside>
      <aside v-else class="sc-panel" :aria-label="localize('Painel lateral')" data-tour="panel">
        <div class="sc-panel__head">
          <div class="sc-seg">
            <button v-if="project" :aria-pressed="panel === 'project'" @click="panel = 'project'">{{ localize('Projeto') }}</button>
            <button :aria-pressed="panel === 'notes'" @click="panel = 'notes'">{{ localize('Paletas') }}</button>
            <button
              :aria-pressed="panel === 'nabc'"
              :title="localize('Inserir e editar neumas NABC')"
              @click="panel = 'nabc'"
            >
              <span>NABC</span>
            </button>
            <button :aria-pressed="panel === 'style'" @click="panel = 'style'">{{ localize('Aparência') }}</button>
          </div>
          <button
            class="sc-btn sc-btn--icon"
            :aria-label="localize('Recolher painel')"
            :title="localize('Recolher painel')"
            aria-expanded="true"
            @click="sidebar = false"
          >
            <PanelLeftClose />
          </button>
        </div>
        <ProjectPanel v-if="project && panel === 'project'" class="embedded" v-bind="projectProps" v-on="projectEvents" />
        <div ref="paletteScroll" class="scroll" v-show="panel==='notes'">
          <Palette
            ref="palettePanel"
            :beginner="preferences.interfaceProfile === 'beginner'"
            @insert-notes="invokeAction('notation.insert')"
            v-model:open="paletteOpen"
            :note="editable ? activeNote : undefined"
            :notes="editable ? chosenNotes : []"
            :control="editable && mode === 'select' ? selectedControl?.symbol : undefined"
            :staff-lines="score?.lines ?? 4"
            @replace-sign="replaceSelectedSign"
            :division="editable && selectedBar?.symbol.kind === 'division' ? selectedBar.symbol.sign : undefined"
            @replace-division="replaceDivision"
            :changing="noteChosen && !selectedBar && mode === 'select'"
            :context-section="mode === 'select' ? selectionSection : undefined"
            :tool="tool"
            :can-edit-control="editable && mode === 'select'"
            :can-insert="editable && !!score && engraving.notes"
            @drag="dragFromPalette"
            @drop-end="finishDrop"
            @tool="chooseTool"
            @edit="editFromPalette"
            :neume="editable ? activeNeume : undefined"
            @after="placeAfter"
            @mark="markFromPalette"
          >
            <template #selection>
              <div class="context-actions" data-section="element">
                <button v-for="id in contextualActions" :key="id" class="sc-btn" :data-action-id="id"
                  :disabled="actionsById.get(id)?.disabled" :title="actionsById.get(id)?.disabledReason"
                  @click="invokeAction(id)">{{ localize(actionsById.get(id)?.label ?? '') }}</button>
              </div>
            </template>
          </Palette>
        </div>
        <div v-if="panel === 'nabc' && score" class="nabc-mode sc-seg" role="group" :aria-label="localize('Neumas NABC')">
          <button :aria-pressed="!nabcEditing" @click="nabcEditing = false">{{ localize('Inserir') }}</button>
          <button :aria-pressed="nabcEditing" @click="editNabc()">{{ localize('Editar') }}</button>
        </div>
        <NabcTools :key="opened + ':' + piece" v-if="panel==='nabc' && score && !nabcEditing" :score="score" :engraving="engraving" :tool="nabcTool"
          :group="lockedGroup ?? currentGroup" :selected="selected" :disabled="!editable" @choose="chooseNabc" @insert="insertNabc"/>
        <div class="scroll" v-if="panel === 'nabc' && nabcEditing">
          <NabcEdit
            v-if="optionsTarget && score && editable"
            :key="optionsKey"
            :target="optionsTarget"
            :engraving="engraving"
            :score="score"
            :range="range"
            :busy="busy"
            @highlight="highlight = $event"
            @change="operate"
          />
          <p v-else class="empty">{{ localize('Selecione um neuma antigo na pauta para editar.') }}</p>
        </div>
        <div ref="appearanceScroll" class="scroll" v-if="panel==='style'">
          <EngravingPanel
            v-model="engraving"
            :score="score ?? undefined"
            :busy="!editable"
            @heading="changeHeading"
            @data="metadata = 'data'"
          >
            <PresetPicker
              :label="t('Estilo')"
              :style="engraving"
              :presets="presets"
              @choose="styles.choose($event)"
              @save="styles.savePreset($event, engraving)"
            />
            <label class="own">
              <span
                >{{ localize('Guardar este estilo nesta partitura') }}<small>{{
                  own
                    ? t('Os ajustes valem só para ela e vão no arquivo.')
                    : t('Sem marcar, os ajustes valem para todas.')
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
    <SplitHandle v-if="leftTaken || paletteShown && sidebar" side="left" />
    <div class="editor">
      <ModernBar
        v-if="modern"
        :model-value="modernOptions"
        @update:model-value="changeModern"
        :busy="busy || !score"
        @print="modernPages?.print()"
        @pdf="modernPages?.pdf()"
      />
      <Teleport v-else-if="view !== 2 && !inspecting" :to="docked ? '#syllable-strip' : 'body'" :disabled="!docked">
        <div class="context-strip" :class="keyboardEntry ? 'keyboard' : mode">
          <template v-if="keyboardEntry">
            <strong class="mode"><Keyboard />{{ localize('Teclado GABC') }}</strong>
            <span class="guidance"
              >{{ localize('Digite notas, sinais e letra: g h_ i. ou ) ri( · a pauta acompanha') }}</span
            >
            <button class="sc-btn" @click="leaveKeyboard">{{ localize('Sair (Esc)') }}</button>
            <GabcEditor
              v-if="!codeVisible && score"
              ref="entryEditor"
              compact
              entry
              :text="code.text.value"
              :git-path="format === 'gabc' ? savedPath : undefined"
              :shortcuts="shortcuts"
              :git-revision="dirty ? 'dirty' : 'saved'"
              :fonts="score ? [tradition(score,engraving,0),tradition(score,engraving,1)] : undefined"
              :groups="code.groups.value"
              :selected="selected"
              :range="range"
              :bar-group="selectedBar?.group"
              @matches="codeMatches = $event"
              @navigate="navigateCode"
              :ready="code.ready.value"
              :converted="false"
              :error="code.error.value"
              :pending="pending"
              :busy="busy"
              :applying="applying"
              @input="code.input($event, 120)"
              @apply="code.apply"
              @reset="code.reset"
            />
          </template>
          <template v-else-if="mode !== 'select'">
            <strong class="mode"><component :is="modeIcons[mode]" />{{ modeLabel }}</strong>
            <span class="guidance" aria-live="polite">{{ localize(guidance) }}</span>
            <button
              class="sc-btn sc-btn--elevated"
              :title="localize('Voltar a selecionar (Esc)')"
              @click="chooseTool()"
            >
              <MousePointer2 />{{ localize('Voltar a selecionar') }}
            </button>
          </template>
          <template v-else-if="elements.length && !range">
            <strong>{{ elements.length }} {{ t('elemento(s)') }}</strong>
            <InkFields
              v-if="inkKeys.length"
              :ink="chosenInk"
              :base="baseInk(inkKind(inkKeys[0]))"
              :disabled="!editable"
              @change="changeInk"
            />
            <span class="guidance" aria-live="polite">{{ localize(guidance) }}</span>
            <button
              class="sc-btn sc-btn--icon sc-btn--danger"
              :aria-label="localize('Excluir seleção')"
              :title="localize('Excluir seleção (Delete)')"
              :disabled="!editable"
              @click="removeElements"
            >
              <Trash2 />
            </button>
            <button
              class="sc-btn sc-btn--icon"
              :aria-label="localize('Limpar seleção')"
              :title="localize('Limpar seleção (Esc)')"
              @click="move(selected)"
            >
              <X />
            </button>
          </template>
          <template v-else-if="range">
            <strong v-if="elements.length">{{ elements.length }} {{ t('elementos ·') }} {{ count }} {{ t('nota(s)') }}</strong>
            <strong v-else>{{ range.first + 1 }}–{{ range.last + 1 }} · {{ count }} {{ t('nota(s)') }}</strong>
            <button class="sc-btn" :title="shortcutTitle('Copiar', 'edit.copy')" @click="selectionAction('copy')">
              {{ localize('Copiar') }}
            </button>
            <button class="sc-btn" :title="shortcutTitle('Recortar', 'edit.cut')" @click="selectionAction('cut')">
              {{ localize('Recortar') }}
            </button>
            <button
              class="sc-btn"
              :title="pasteTitle"
              :disabled="!copied"
              @click="selectionAction('paste')"
            >
              {{ localize('Colar') }}
            </button>
            <button class="sc-btn" :title="shortcutTitle('Duplicar', 'edit.duplicate')" @click="selectionAction('duplicate')">
              {{ localize('Duplicar') }}
            </button>
            <button
              class="sc-btn sc-btn--icon"
              :aria-label="localize('Transpor para cima')"
              :title="localize('Transpor para cima (↑)')"
              @click="selectionAction('transpose', 1)"
            >
              <NoteUpIcon />
            </button>
            <button
              class="sc-btn sc-btn--icon"
              :aria-label="localize('Transpor para baixo')"
              :title="localize('Transpor para baixo (↓)')"
              @click="selectionAction('transpose', -1)"
            >
              <NoteDownIcon />
            </button>
            <button
              class="sc-btn sc-btn--icon sc-btn--danger"
              :aria-label="localize('Excluir seleção')"
              :title="localize('Excluir seleção (Delete)')"
              @click="selectionAction('delete')"
            >
              <Trash2 />
            </button>
            <button
              class="sc-btn sc-btn--icon"
              :aria-label="localize('Limpar seleção')"
              :title="localize('Limpar seleção (Esc)')"
              @click="move(selected)"
            >
              <X />
            </button>
          </template>
          <form v-else-if="(blank || starterDraft) && !docked" class="starter" @submit.prevent="createSyllables">
            <label for="starter">{{ localize('Comece pela letra') }}</label>
            <input
              id="starter"
              ref="starterInput"
              v-model="starter"
              class="sc-input sc-serif"
              placeholder="Ky-ri-e e-le-i-son"
              autocomplete="off"
            />
            <button class="sc-btn sc-btn--elevated" :disabled="!editable || !blank || !starterDraft" :title="!blank ? localize('A partitura já foi editada. Limpe o campo de letra inicial para continuar.') : undefined">
              {{ localize('Criar sílabas') }}
            </button>
          </form>
          <template v-else>
            <span class="guidance" aria-live="polite">{{ localize(guidance) }}</span>
            <button
              v-if="copied"
              class="sc-btn"
              :disabled="actionsById.get('edit.paste')?.disabled"
              :title="actionsById.get('edit.paste')?.disabledReason ?? pasteTitle"
              @click="selectionAction('paste')"
            >
              <ClipboardPaste />{{ localize('Colar') }}
            </button>
          </template>
        </div>
      </Teleport>
      <div class="panes">
        <div v-if="view !== 2" class="canvas">
          <div
            class="workspace"
            :class="maestroOpen && maestroTool ? 'maestro-workspace' : modern ? 'hand' : mode"
            :inert="pending || applying"
            ref="workspace"
            @pointerdown.capture="workspacePress"
            @click.capture="maestroOpen && maestroTool && $event.stopPropagation()"
            @dblclick.capture="maestroOpen && maestroTool && $event.stopPropagation()"
            @dblclick="modern && editModernChord($event)"
            @contextmenu.capture="maestroOpen && maestroTool && ($event.preventDefault(), $event.stopPropagation())"
            @pointermove.capture="moveMaestroStroke"
            @pointerup.capture="finishMaestroStroke"
            @pointercancel.capture="cancelMaestroStroke"
            @lostpointercapture="cancelMaestroStroke"
            @pointerdown="viewGesture($event, workspace, modern ? 'hand' : viewTool, zoom, magnify)"
            @contextmenu="viewTool && $event.preventDefault()"
          >
            <ModernPages
              v-if="modern && score"
              ref="modernPages"
              :score="score"
              :piece="piece"
              :name="name"
              :engraving="engraving"
              :options="modernOptions"
              :maestro="maestroVisible && activeMaestro.length>0"
              :maestro-output="maestroOutput && activeMaestro.length>0"
              :zoom="zoom"
              :selected="selected"
              @select="moveAndHear"
              @error="fail"
              @saved="notify(t('PDF salvo em ') + $event)"
            />
            <div v-else-if="score" class="sheet-frame" :style="{
              width: 'var(--notker-gesture-width, ' + paperWidth * zoom / 100 + 'px)',
              height: sheet ? 'var(--notker-gesture-height, ' + sheet.paperHeight * zoom / 100 + 'px)' : undefined,
            }">
              <Sheet
                navigation-surface
                :score="shownScore"
                :maestro="maestroVisible ? activeMaestro : undefined"
                :booklet="activeBooklet"
                :booklet-tool="bookletTool"
                :booklet-before="bookletBefore"
                :booklet-selected="bookletSelected"
                :booklet-first="piece>0"
                @booklet-gap="selectBookletGap"
                @booklet-select="selectBooklet"
                @booklet-gaps="acceptBookletGaps"
                @booklet-missing="bookletMissing=$event"
                :engraving="engraving"
                :inspect="inspecting"
                :selected="selectionCleared || selectedBar || elements.length ? -1 : selected"
                :elements="elements"
                @pick="pick"
                :selected-bar="selectedBar?.symbol"
                @bar="selectBar"
                :erasing="erasing"
                :writing="writing"
                :viewing="!!viewTool"
                @erase="erase"
                @miss="missed"
                :tool="tool"
                :nabc-tool="nabcTool"
                @insert-nabc="insertNabc"
                :preview-step="
                  editable && !lyricsChanged && !translationDraft.length && !inline && !context && !textTarget ? previewStep : undefined
                "
                @shift="shiftNote"
                @hint="noteHint = $event"
                @error="fail"
                @insert="place"
                @hover="hover = $event"
                @cancel="chooseTool()"
                :zoom="zoom"
                @select="selectSheetNote"
                ref="sheet"
                :palette-drag="paletteDrag"
                :inline="inlineTarget"
                :range="range"
                :anchor="anchor"
                :highlight="highlight"
                :matches="pending ? undefined : codeMatches"
                @span="span"
                @context="openMenu"
                @nabc="operate"
                @drop-action="onNote"
                @lyric="editInline"
                title-hint
                @title="editHeading"
                @text="openText"
                @above="editAbove"
                @translation="translate"
                @comment="editComment"
              />
            </div>
            <p v-else-if="editable" class="muted">{{ localize('Nenhuma peça para exibir. Abra uma partitura.') }}</p>
          </div>
          <div v-if="!modern" class="readout">
            <button v-if="!currentBooklet.active || bookletMissing" class="nabc-issue"
              :disabled="!bookletReady" @click="invokeAction('booklet.text')">{{ localize('Revisar conteúdo entre pautas') }}</button>
            <button
              v-if="issues.length"
              class="nabc-issue"
              :disabled="!editable"
              :title="
                t('Revisar campo NABC sem desenho · ') + issues[issueIndex]?.codes.join(', ')
              "
              @click="reviewNabc"
            >
              {{ issues.length }}
              {{ issues.length === 1 ? t('campo sem desenho') : t('campos sem desenho') }}
            </button>
            <span
              v-if="(score?.nabcLines ?? 0) > 2"
              :title="localize('Só as duas primeiras camadas são desenhadas. As demais são preservadas.')"
              >{{ t('NABC · 2 de') }} {{ score.nabcLines }}</span
            >
            <span
              v-else-if="score?.nabc && dirty"
              :title="localize('Use a aba NABC para inserir ou clique duplo no neuma para editar.')"
              >{{ localize('Revisar NABC') }}</span
            >
            <span v-if="tool && hover" class="position">{{ tools[tool] }} · {{ destination }}</span>
            <span v-else-if="noteHint" class="position">{{ noteHint }}</span>
            <span
              v-else-if="note && !range && !elements.length"
              class="position"
              :title="t('Nota ') + (selected + 1) + ' de ' + notes.length"
              >{{ pitchNames[note.pitch ?? ''] || note.position }} · {{ note.shape }}</span
            >
          </div>
          <div class="sc-zoom">
            <button :aria-label="localize('Ajustar à largura')" :title="localize('Ajustar à largura')" @click="fit">
              <Scan />
            </button>
            <button :aria-label="localize('Diminuir zoom')" :title="localize('Diminuir zoom')" @click="zoomTo(zoom - 10)">
              <Minus />
            </button>
            <button :aria-label="localize('Aumentar zoom')" :title="localize('Aumentar zoom')" @click="zoomTo(zoom + 10)">
              <Plus />
            </button>
            <button :title="shortcutTitle('Restaurar zoom', 'view.zoomReset')" @click="zoomTo(100)">{{ Math.round(zoom) }}%</button>
          </div>
        </div>
        <SplitHandle v-if="codeShown && view === 1 || reference || guide" />
        <GabcEditor
          v-if="codeShown"
          ref="sourceEditor"
          :key="piece"
          :class="{ split: view === 1 }"
          :text="code.text.value"
              :git-path="format === 'gabc' ? savedPath : undefined"
              :shortcuts="shortcuts"
              :git-revision="dirty ? 'dirty' : 'saved'"
              :fonts="score ? [tradition(score,engraving,0),tradition(score,engraving,1)] : undefined"
          :groups="code.groups.value"
          :selected="selected"
          :range="range"
          :entry="keyboardEntry"
          :bar-group="keyboardEntry ? selectedBar?.group : undefined"
          @matches="codeMatches = $event"
          @navigate="navigateCode"
          :ready="code.ready.value"
          :converted="code.converted.value"
          :error="code.error.value"
          :pending="pending"
          :busy="busy"
          :applying="applying"
          @input="code.input($event, keyboardEntry ? 120 : 400)"
          @apply="code.apply"
          @reset="code.reset"
        />
        <p v-else-if="view === 2 && !score" class="muted">{{ localize('Abra um arquivo com uma peça.') }}</p>
        <ReferencePanel
          v-if="referenceUsed"
          v-show="reference && !guide"
          :source="imported"
          @close="reference = false"
        />
        <GuidePanel v-if="guide" v-model="guide" @close="guide = undefined" />
      </div>
      <NoticeToast
        v-if="notice && !context && !textTarget && !cleaning && !adjusting && splitGroup === undefined"
        :message="notice"
        :error="failed"
        @close="dismiss"
        @report="feedback = 'problem'"
      />
      <div v-else-if="recoveryWarning" role="status" class="notice sc-toast">{{ recoveryWarning }}</div>
    </div>
    </div>
    <ImagePreview v-if="!folioFiles.file.value && shownImage" :name="shownImage"
      :src="folioFiles.assets.value[shownImage]" @close="pickedImage = undefined" />
  </main>

  <HelpDialog v-if="help" @close="help = false" @tutorial="openTutorial" />
  <AboutDialog v-if="about" @close="about = false" />
  <UpdateDialog v-if="updateDialog" :result="updateResult" :checking="checkingUpdates" :failed="updateFailed"
    :open-failed="updateOpenFailed" :opening="updateOpening" @close="updateDialog = false"
    @check="checkUpdates" @open="openUpdateLink" />
  <GitDialog v-if="gitDialog" :dirty="dirty" @close="gitDialog = false" />
  <FeedbackDialog
    v-if="feedback"
    :kind="feedback"
    :score="!welcome && !!score"
    :last-error="lastError"
    :project="!!project"
    :piece="piece"
    :document="score ? `${format}, ${pages.length} peça(s), ${score.groups.length} sílabas` : undefined"
    @close="feedback = undefined"
  />
  <p class="sr-only" aria-live="polite">{{ announcement }}</p>

  <div v-if="creating" class="overlay sc-backdrop" @pointerdown.self="creating = false">
    <section v-dialog ref="creationDialog" class="sc-dialog" tabindex="-1" role="dialog"
      aria-modal="true" aria-labelledby="creation-title">
      <h2 class="sc-dialog__title" id="creation-title">{{ localize(addingTo === undefined ? 'Nova partitura' : 'Adicionar canto') }}</h2>
      <button class="sc-btn sc-btn--filled" data-start="blank" :disabled="busy" @click="addingTo === undefined ? startScore('blank') : addChant('blank')">
        {{ localize('Começar do zero') }}
      </button>
      <template v-if="addingTo === undefined">
        <button v-for="id in ['file.gregobase', 'file.reference']" :key="id"
          class="sc-btn sc-btn--elevated" :disabled="actionsById.get(id)?.disabled"
          @click="startScore(id)">{{ actionsById.get(id)?.label }}</button>
      </template>
      <template v-else>
        <button class="sc-btn sc-btn--elevated" :disabled="busy" @click="addChant('gregobase')">
          {{ actionsById.get('file.gregobase')?.label }}
        </button>
        <button class="sc-btn sc-btn--elevated" :disabled="busy" @click="addChant('file')">
          {{ localize('Importar…') }}
        </button>
        <template v-if="addableRecent.length">
          <h3>{{ localize('Últimos arquivos abertos') }}</h3>
          <div class="creation-recent">
            <button v-for="file in addableRecent" :key="file.path" class="sc-btn" :title="file.path"
              :disabled="busy" @click="addChant([file.path])">{{ file.name }}</button>
          </div>
        </template>
      </template>
      <div class="sc-dialog__actions">
        <button class="sc-btn" @click="creating = false">{{ localize('Cancelar') }}</button>
      </div>
    </section>
  </div>
  <GregoBaseSearch
    v-if="gregobase"
    :busy="busy"
    :notice="notice"
    @open="chooseChant"
    @close="closeGregobase"
  />

  <SyllableWindow
    v-if="lockedGroup !== undefined && score?.groups[lockedGroup]"
    ref="syllable"
    v-model:zoom="syllableZoom"
    :inert="dialog"
    :score="score"
    :group="lockedGroup"
    :engraving="engraving"
    :selected="selectionCleared ? -1 : selected"
    :selected-bar="selectedBar?.symbol"
    :elements="elements"
    @pick="pick"
    :range="range"
    :anchor="anchor"
    :highlight="highlight"
    :tool="tool"
    :nabc-tool="nabcTool"
    :erasing="erasing"
    :writing="writing"
    :view-tool="viewTool"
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
    @miss="missed"
    @erase="erase"
    @select="selectSheetNote"
    @shift="shiftNote"
    @history="undo"
    @play="togglePlayback"
    @close="closeSyllable"
  />

  <ScoreMenu
    v-if="context && score?.groups[context.group]"
    :target="context"
    :group="score.groups[context.group]"
    :notes="menuNotes"
    :text="menuText"
    :line-break="menuBreak"
    :busy="busy"
    :notice="failed ? notice : ''"
    @close="closeMenu"
    @edit="context.index !== undefined && onNote(context.index, $event)"
    @ink="changeInk"
    @run="runMenu"
  />
  <NoteDialog
    v-if="adjusting && score && activeNote && currentGroup >= 0"
    :key="optionsKey"
    :figure-request="openFigures ? figureRequest : 0"
    :score="score"
    :group="currentGroup"
    :note="activeNote"
    :busy="busy"
    :notice="failed ? notice : ''"
    @close="adjusting = false"
    @change="operate"
    @edit="onNote"
  />
  <SplitDialog
    v-if="splitGroup !== undefined && score?.groups[splitGroup]"
    :group="score.groups[splitGroup]"
    :group-index="splitGroup"
    :selected="selected"
    :busy="busy"
    :notice="failed ? notice : ''"
    @close="splitGroup = undefined"
    @apply="splitSyllable"
  />
  <TextMenu
    v-if="textTarget && score"
    :key="textTarget.role + textTarget.x + ':' + textTarget.y"
    v-model="engraving"
    :role="textTarget.role"
    :x="textTarget.x"
    :y="textTarget.y"
    :letter="initialGroup < 0 ? undefined : initialLetter(score.groups[initialGroup].lyric)"
    :lines="score.lines"
    :own="own"
    :busy="busy"
    :notice="failed ? notice : ''"
    @close="closeMenu"
    @letter="changeInitial"
    @run="runText"
  />
  <div v-if="inline" class="inline-back" @pointerdown.self="inlineLyric?.leave()">
    <InlineLyric
      ref="inlineLyric"
      :key="inline.group"
      :lyric="bareLyric(score.groups[inline.group].lyric)"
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
        <template v-if="removing === 'delete' && elements.length"
          >{{ t('Excluir') }} {{ elements.length }} {{ t('elementos?') }}</template
        >
        <template v-else
          >{{ removing === 'cut' ? 'Recortar' : 'Excluir' }} {{ count }} {{ t('nota(s)?') }}</template
        >
      </h2>
      <p class="sc-dialog__body sc-serif affected">
        {{ affected.map((g) => g.lyric || '∅').join(' · ') }}
      </p>
      <p v-if="removing === 'delete' && elements.length" class="sc-dialog__body">
        {{ t('Sai só o que está selecionado, com') }} {{ elementNotes.length }} {{ t('nota(s). Ctrl+Z desfaz.') }}
      </p>
      <p v-else class="sc-dialog__body">
        {{ t('A letra, os sinais de pauta e') }}
        {{ affected.reduce((n, g) => n + g.comments.length, 0) }} {{ t('comentário(s) ficam no lugar.') }}
      </p>
      <p v-if="affected.some((g) => g.nabc)" class="sc-note">
        {{ t('Confira o alinhamento da transcrição NABC preservada.') }}
      </p>
      <div class="sc-dialog__actions">
        <button
          ref="cancelRemove"
          class="sc-btn sc-btn--elevated"
          @click="removing = undefined"
        >
          {{ localize('Cancelar') }}</button
        ><button ref="approveRemove" class="sc-btn sc-btn--filled" @click="confirmRemove">
          {{ removing === 'cut' ? 'Recortar' : 'Excluir' }}
        </button>
      </div>
    </section>
  </div>
  <PrintPreview
    v-if="printing"
    :scores="pages"
    :maestro="maestro"
    :initial-booklet="booklet"
    v-model:maestro-output="maestroOutput"
    :indices="printIndices"
    :piece="piece"
    :name="name"
    :engraving="engraving"
    @close="printing = false"
  >
    <EngravingPanel v-model="engraving">
      <PresetPicker :label="t('Estilo')" :style="engraving" :presets="presets"
        @choose="styles.choose($event)" @save="styles.savePreset($event, engraving)" />
    </EngravingPanel>
  </PrintPreview>
</template>

<style scoped>
/* O Projeto dentro do painel lateral dispensa a própria moldura. */
aside > .embedded { width: auto !important; flex: 1 !important; margin: 0; border: 0; box-shadow: none; background: none; }
aside > .embedded :deep(.sc-panel__title) { display: none; }
aside.rail button[aria-pressed='true'] { color: var(--rubric); background: var(--rubric-wash); }
.creation-recent { display: flex; flex-direction: column; max-height: 35vh; overflow: auto; }
.score-area { display: contents; }
.score-area.covered > .editor, .score-area.covered > .editor ~ * { display: none !important; }
.context-actions { display: grid; gap: 6px; padding: 0 10px 10px; }

.home {
  padding: 0;
  background: none;
  box-shadow: none;
}
.home:disabled {
  opacity: 1;
}
.nabc-mode {
  margin: 4px 14px 8px;
}
.nabc-mode > button {
  flex: 1;
  justify-content: center;
}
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
