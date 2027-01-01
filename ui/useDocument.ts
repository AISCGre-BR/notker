import { computed, ref, shallowRef, watch, onBeforeUnmount, type Ref } from 'vue'
import { invoke } from './timing'
import { failedAction } from './errors'
import { listen } from '@tauri-apps/api/event'
import { applyPagePatch, type PagePatch } from './pagePatch'
import { getCurrentWindow } from '@tauri-apps/api/window'
import type { LyricChange } from './lyrics'
import type { Clean } from './clean'
import type { Engraving } from './engraving'
import { useGabc } from './useGabc'
import { eraseAll } from './selection'
import type { SourceGroup } from './gabcPositions'
import { latexSource } from './latex'
import { base64 } from './export'
import { saveExport } from './provenance'
import { transcribe, pickReference, type ReferenceSource } from './reference'
import type { MaestroMark, MaestroOperation, MaestroDraft } from './maestro'
import type { BookletEntry, BookletBlock } from './booklet'
import type { Folio } from './folioCompose'
import { readSession, writeSession, type LastSession } from './lastSession'
import { readPreferences, type Preferences } from './preferences'
import { t } from './i18n'
import { readRecovery, writeRecovery, clearRecovery, type Recovery } from './recovery'
import {
  glySupport,
  simpleShapes,
  untitled,
  type Action,
  type Format,
  type Group,
  type Insertion,
  type Operation,
  type Passage,
  type Range,
  type Score,
} from './model'

type View = {
  pages: Score[]
  revision?: number
  patch?: PagePatch
  stale?: boolean
  dirty: boolean
  canUndo: boolean
  canRedo: boolean
  project?: [string,number][] | null
  maestro?: MaestroMark[][]
  booklet?: BookletEntry[]
  folio?: Folio | null
  chantIds?: string[]
}

type Opened = { name: string; format: Format; view: View; path?: string | null }
type OpenFile = Opened | { name: string; mime: string; embedded: Opened | null }
export type Recent = { path: string; name: string; folder: string }
/** Texto que a interface ainda não entregou ao documento, e como salvar tudo. */
export type Drafts = { unsaved: () => boolean; save: () => Promise<boolean> }
type Saved = { name: string; count: number; path?: string | null }

export function useDocument(codeVisible: Ref<boolean>, start: Preferences['start'], drafts: Drafts) {
  const name = ref('Sem título.gabc')
  const format = ref<Format>('gabc')
  const savedPath = ref<string>()
  const autoSaving = ref(false)
  const autoSaved = ref(false)
  // Um conflito ou falha só é resolvido por uma gravação explícita bem-sucedida
  // ou pela troca de documento. Editar/dismissar o aviso não reativa a gravação.
  const autoSaveBlocked = ref('')
  const restoredSession = shallowRef<LastSession>()
  const changed = ref(false)
  const canUndo = ref(false)
  const canRedo = ref(false)
  const busy = ref(false)
  const notice = ref('')
  const failed = ref(false)
  const lastError = ref('')
  const pages = shallowRef<Score[]>([])
  let revisionNumber: number | undefined
  const project = ref<[string,number][] | null>(null)
  const maestro = shallowRef<MaestroMark[][]>([])
  const booklet = shallowRef<BookletEntry[]>([])
  const folio = shallowRef<Folio>()
  const chantIds = shallowRef<string[]>([])
  const piece = ref(0)
  const score = computed(() => pages.value[piece.value])
  // A letra inicial substitui apenas o modelo de uma peça nova, nunca
  // uma peça aberta com conteúdo coincidentemente igual ao desse modelo.
  const starting = ref(false)
  watch(score, (next, before) => {
    if (starting.value && JSON.stringify(next?.groups) !== JSON.stringify(before?.groups))
      starting.value = false
  }, { flush: 'sync' })
  watch(piece, () => (starting.value = false), { flush: 'sync' })
  const selected = ref(0)
  const anchor = ref<number>()
  const range = computed<Range | undefined>(() =>
    anchor.value === undefined
      ? undefined
      : {
          first: Math.min(anchor.value, selected.value),
          last: Math.max(anchor.value, selected.value),
        },
  )
  const notes = computed(
    () => score.value?.groups.flatMap((g) => g.symbols.filter((s) => s.kind === 'note')) ?? [],
  )
  const note = computed(() => notes.value[selected.value])
  const code = useGabc(codeVisible, piece, score, busy, async (piece, text) => {
    const [view, locations] = await invoke<[View, SourceGroup[]]>('apply_gabc', { piece, text })
    code.accept(view.pages[piece])
    show(view)
    return locations
  })
  const dirty = computed(() => changed.value || code.pending.value || recoveredDirty.value)
  const editable = computed(() => !busy.value && !code.pending.value)
  let timer: ReturnType<typeof setTimeout>
  const recovery = shallowRef(readRecovery())
  const recoveryWarning = ref('')
  const recoveredDirty = ref(false)
  const recoveredDraft = ref<string | null>(null)
  function acceptRecoveryDraft() {
    recoveredDraft.value = null
  }
  let recoveryGeneration = 0
  let recoveryTimer: ReturnType<typeof setTimeout>
  function discardRecovery() {
    recoveryGeneration++
    clearTimeout(recoveryTimer)
    try {
      clearRecovery()
    } catch {
      recoveryWarning.value = 'O armazenamento local não está disponível.'
    }
    recovery.value = undefined
  }
  async function restoreRecovery() {
    const copy = recovery.value
    if (!copy) return
    return run(async () => {
      const view = await invoke<View>('restore_recovery', { format: copy.format, text: copy.text })
      imported.value = undefined
      savedPath.value = undefined
      autoSaveBlocked.value = ''
      autoSaved.value = false
      welcome.value = false
      starting.value = false
      code.reset()
      name.value = copy.name
      format.value = copy.format === 'notker' || glySupport ? copy.format : 'gabc'
      show(view)
      piece.value = Math.min(copy.piece, pages.value.length - 1)
      recoveredDirty.value = true
      recoveredDraft.value = copy.draft
      recovery.value = undefined
      return copy
    }, true)
  }
  watch(
    [
      pages,
      changed,
      code.text,
      code.pending,
      name,
      format,
      piece,
      recoveredDirty,
      recoveredDraft,
      busy,
    ],
    () => {
      const generation = ++recoveryGeneration
      clearTimeout(recoveryTimer)
      if (recovery.value) return
      if (!dirty.value) {
        try {
          clearRecovery()
        } catch {
          /* não há revisão pendente */
        }
        return
      }
      recoveryTimer = setTimeout(async () => {
        if (busy.value) return
        try {
          const [text, recoveryFormat] = await invoke<[string, Format]>('recovery_text')
          if (generation !== recoveryGeneration || recovery.value) return
          const copy: Recovery = {
            format: recoveryFormat,
            name: name.value,
            piece: piece.value,
            text,
            draft: code.pending.value ? code.text.value : recoveredDraft.value,
            time: Date.now(),
          }
          writeRecovery(copy)
          recoveryWarning.value = ''
        } catch (error) {
          if (generation === recoveryGeneration)
            recoveryWarning.value = 'Recuperação: ' + String(error)
        }
      }, 700)
    },
  )

  onBeforeUnmount(() => {
    clearTimeout(timer)
    clearTimeout(recoveryTimer)
    recoveryGeneration++
    unmounted = true
    stopListening?.()
    stopDropListening?.()
  })

  function dismiss() {
    clearTimeout(timer)
    notice.value = ''
    failed.value = false
  }
  function notify(message: string) {
    clearTimeout(timer)
    notice.value = message
    failed.value = false
    timer = setTimeout(dismiss, 5000)
  }
  // Um erro fica visível até ser fechado ou até a próxima operação.
  function fail(message: string) {
    clearTimeout(timer)
    notice.value = lastError.value = message
    failed.value = true
  }

  // Sem arquivo na linha de comando, a tela inicial oferece por onde começar.
  const welcome = ref(false)
  watch(
    [name, dirty, welcome],
    () => {
      void getCurrentWindow().setTitle(
        welcome.value ? 'Notker' : (dirty.value ? '• ' : '') + name.value + ' — Notker',
      )
    },
    { immediate: true },
  )

  function select(index: number, extend = false) {
    anchor.value = extend ? (anchor.value ?? selected.value) : undefined
    selected.value = Math.max(0, Math.min(index, notes.value.length - 1))
  }

  function show(view: View) {
    project.value=view.project??null
    maestro.value=view.maestro??[]
    booklet.value=view.booklet??[]
    folio.value = view.folio ?? undefined
    chantIds.value = view.chantIds ?? []
    if(project.value) format.value='notker'
    else if(format.value==='notker')format.value='gabc'
    revisionNumber = view.revision
    pages.value = view.pages
    changed.value = view.dirty
    canUndo.value = view.canUndo
    canRedo.value = view.canRedo
    piece.value = Math.max(0, Math.min(piece.value, pages.value.length - 1))
    select(selected.value)
  }

  async function run<T>(task: () => Promise<T>, discard = false) {
    if (busy.value || (code.pending.value && !discard)) return
    busy.value = true
    if (failed.value) dismiss()
    try {
      return await task()
    } catch (e) {
      const action = failedAction(String(e))
      fail(action ? `${t(action)}: ${t(String(e))}` : t(String(e)))
    } finally {
      busy.value = false
    }
  }

  function previewStep(group: number, index: number, delta: number) {
    return invoke<Group>('preview_step', { piece: piece.value, group, index, delta })
  }

  function edit(type: Action, value?: number) {
    if (!editable.value || !note.value) return
    return run(async () => {
      const index = selected.value
      const edit =
        type in simpleShapes ? { type: 'shape', value: { shape: type } } : { type, value }
      const target = piece.value
      let view = await invoke<View>('edit_note', { piece: target, index, edit,
        ...(revisionNumber === undefined ? {} : { baseRevision: revisionNumber }),
      })
      if (view.patch) {
        const next = applyPagePatch(pages.value, revisionNumber, view.patch)
        if (next) view = { ...view, pages: next }
        else view = await invoke<View>('editor_view')
      }
      show(view)
      if (view.stale) {
        fail(t('A partitura mudou. Tente novamente.'))
        return
      }
      if (piece.value !== target) return
      if (type === 'step') {
        select(index)
        return note.value
      }
      if (type === 'insert') {
        select(index + 1)
        return note.value
      }
    })
  }

  function insert(slot: Insertion) {
    return run(async () => {
      const target = piece.value
      const [view, index] = await invoke<[View, number]>('insert_note', { piece: target, slot })
      show(view)
      if (piece.value !== target) return
      select(index)
      return note.value
    })
  }

  function change(operation: Operation) {
    return run(async () => {
      show(await invoke<View>('change_score', { piece: piece.value, operation }))
      return true
    })
  }
  const copied = ref(0)
  const inlineCopy = ref(false)
  /** `scattered` leva notas que não são vizinhas. Sem ele, vale o trecho selecionado. */
  function passage(type: Passage, delta = 0, details: object = {}, scattered?: number[]) {
    const { first, last } = range.value ?? { first: selected.value, last: selected.value }
    return run(async () => {
      const target = piece.value
      const [view, start, end] = await invoke<[View, number, number]>('edit_passage', {
        piece: target,
        first,
        last,
        ...(scattered && { notes: scattered }),
        action: { type, delta, ...details },
      })
      if (type === 'copy' || type === 'cut') {
        copied.value = last - first + 1
        inlineCopy.value = pages.value[target].groups.some((g) => {
          const groupNotes = g.symbols.filter((s) => s.kind === 'note')
          return (
            groupNotes.length > copied.value &&
            groupNotes.some((n) => n.index === first) &&
            groupNotes.some((n) => n.index === last)
          )
        })
      }
      if (type === 'copy') {
        notify(copied.value + ' nota(s) copiadas no Notker.')
        return true
      }
      show(view)
      if (piece.value === target) {
        select(start)
        if (end > start) select(end, true)
      }
      return true
    })
  }

  function setMetadata(changes: { name: string; value: string | null }[]) {
    return run(async () => {
      show(await invoke<View>('set_metadata', { piece: piece.value, changes }))
      return true
    })
  }

  /** Apaga elementos de vários tipos em uma só revisão. */
  function eraseElements(keys: string[], extra: { name: string; value: string }[] = []) {
    return run(async () => {
      const { operations, notes, headers } = eraseAll(keys, score.value.groups)
      show(
        await invoke<View>('erase_elements', {
          piece: piece.value,
          operations,
          notes,
          headers: [
            ...headers.map((name) => ({ name, value: name === 'name' ? untitled : null })),
            ...extra,
          ],
        }),
      )
      select(notes[0] ?? selected.value)
      return true
    })
  }

  /** Várias mudanças em uma só revisão, para desfazer de uma vez. */
  function changeAll(operations: Operation[]) {
    return run(async () => {
      show(
        await invoke<View>('erase_elements', { piece: piece.value, operations, notes: [], headers: [] }),
      )
      return true
    })
  }

  function setChord(group: number, value: string) {
    return run(async () => {
      show(await invoke<View>('set_chord', { piece: piece.value, group, value }))
      return true
    })
  }
  function setLyrics(changes: LyricChange[]) {
    return run(async () => {
      show(await invoke<View>('set_lyrics', { piece: piece.value, changes }))
      return true
    })
  }

  function undo(redo = false) {
    return run(async () => show(await invoke<View>('history', { redo })))
  }

  /** Diz se dá para sair do documento. `draft`: há texto em uma janela aberta, que Salvar não alcança. */
  async function confirmDiscard(draft = false) {
    if (!dirty.value && !draft && !drafts.unsaved()) return true
    let answer: 'save' | 'discard' | 'cancel'
    busy.value = true
    try {
      answer = await invoke('confirm_discard', { save: !draft })
    } catch (error) {
      fail(String(error))
      return false
    } finally {
      busy.value = false
    }
    return answer === 'save' ? drafts.save() : answer === 'discard'
  }
  /** Troca de documento, depois de oferecer salvar o atual. */
  async function replace<T>(task: () => Promise<T>) {
    if (busy.value || !(await confirmDiscard())) return
    return run(task, true)
  }

  const recent = ref<Recent[]>([])
  async function refreshRecent() {
    try {
      recent.value = (await invoke<Recent[]>('recent_files')) ?? []
    } catch {
      recent.value = []
    }
  }
  // Muda a cada documento aberto, mesmo que o nome se repita.
  const opened = ref(0)
  const imported = shallowRef<ReferenceSource>()
  const scanning = ref<{ page: number; total: number; cancelled: boolean }>()
  function adopt(file: Opened, reference?: ReferenceSource) {
    starting.value = false
    code.reset()
    recoveredDirty.value = false
    recoveredDraft.value = null
    name.value = file.name
    savedPath.value = file.path || undefined
    autoSaveBlocked.value = ''
    autoSaved.value = false
    format.value = file.format
    selected.value = piece.value = 0
    dismiss()
    show(file.view)
    imported.value = reference
    welcome.value = false
    opened.value++
    void refreshRecent()
  }

  async function open(file: OpenFile) {
    if (!('mime' in file)) return adopt(file)
    const bytes = await invoke<ArrayBuffer>('take_reference')
    const original = new File([bytes], file.name, { type: file.mime })
    if (file.embedded) return adopt(file.embedded, { file: original })

    // Até terminar a leitura, o documento e o histórico anteriores continuam intactos.
    scanning.value = { page: 0, total: 0, cancelled: false }
    try {
      const result = await transcribe(original, (page, total) => {
        if (scanning.value?.cancelled) return false
        scanning.value = { page, total, cancelled: false }
        return true
      })
      if (scanning.value.cancelled) return
      const reference = { file: original, review: result.review }
      if (!result.pages.length) {
        const view = await invoke<View>('start_document', { example: false })
        return adopt({ name: untitled + '.gabc', format: 'gabc', view }, reference)
      }
      const view = await invoke<View>('open_transcription', { pages: result.pages })
      const name = file.name.replace(/\.[^.]+$/, '') + '.gabc'
      adopt({ name, format: 'gabc', view }, reference)
    } finally {
      scanning.value = undefined
    }
  }

  function openRecent(path: string) {
    return replace(async () => {
      try {
        await open(await invoke<OpenFile>('open_recent', { path }))
      } finally {
        void refreshRecent()
      }
    })
  }

  // Um arquivo aberto pelo sistema enquanto o app já está em uso.
  const incoming = ref(false)
  let stopListening: (() => void) | undefined
  let stopDropListening: (() => void) | undefined
  let unmounted = false
  listen('incoming-file', () => (incoming.value = true))
    .then((stop) => {
      if (unmounted) stop?.()
      else stopListening = stop
    })
    .catch(() => {})
  listen<string>('file-drop-error', (event) => fail(t(event.payload)))
    .then((stop) => {
      if (unmounted) stop?.()
      else stopDropListening = stop
    })
    .catch(() => {})

  function openDroppedCopy(file: File) {
    return replace(async () => {
      if (file.size > 64 * 1024 * 1024)
        throw t('Arquivo grande demais para importar ao soltar; use Abrir.')
      const opened = await invoke<OpenFile>('open_dropped_copy', { name: file.name, data: await base64(file) })
      await open(opened)
      if (!('mime' in opened)) notify(t('Cópia aberta. Salve para escolher o arquivo de destino.'))
    })
  }

  function openIncoming() {
    if (busy.value) return
    incoming.value = false
    return replace(async () => {
      const file = await invoke<OpenFile | null>('incoming_file')
      if (file) await open(file)
    })
  }

  function load(kind: 'open' | 'media' | 'reference' | 'new' | 'example' = 'open') {
    return replace(async () => {
      if (kind === 'new' || kind === 'example' || kind === 'reference') {
        const reference = kind === 'reference' ? await pickReference() : undefined
        if (kind === 'reference' && !reference) return
        const example = kind === 'example'
        adopt({
          name: example ? 'Omnes qui in Christo.gabc' : 'Sem título.gabc',
          format: 'gabc',
          view: await invoke<View>('start_document', { example }),
        }, reference)
        starting.value = !example
        return
      }
      const file = await invoke<OpenFile | null>('open_file', { mediaOnly: kind === 'media' })
      if (file) await open(file)
    })
  }

  function openGregobase(id: number, clean: Clean) {
    return replace(async () => {
      adopt(await invoke<Opened>('gregobase_open', { id, clean }))
      return true
    })
  }

  // Uma nota em cada sílaba da letra digitada; a melodia é ajustada depois.
  function startWithLyrics(text: string) {
    if (!starting.value) return
    return run(async () => {
      const words = text.trim().split(/\s+/)
      const syllables = words.map((word) => word.split('-'))
      if (syllables.flat().some((s) => !s || /[()%]/.test(s)))
        throw 'Use hífen só entre sílabas, sem parênteses nem %.'
      // O título e o estilo escolhidos antes da letra continuam na peça.
      const headers = (score.value?.headers ?? [['name', untitled]])
        .filter(([, value]) => !value.includes('\n'))
        .map(([name, value]) => name + ': ' + value + ';\n')
        .join('')
      const body = syllables.map((word) => word.map((s) => s + '(g)').join('')).join(' ')
      const [view] = await invoke<[View, SourceGroup[]]>('apply_gabc', {
        piece: piece.value,
        text: headers + '%%\n(c4) ' + body + ' (::)\n',
      })
      code.reset()
      selected.value = 0
      show(view)
      starting.value = false
      return true
    })
  }

  function maestroChange(operation: MaestroOperation) {
    return run(async () => { show(await invoke<View>('maestro_change', { piece: piece.value, operation })); return true })
  }
  function saveBooklet(entries: (BookletBlock[] | null)[]) {
    return run(async () => {
      show(await invoke<View>('project_booklet', { entries }))
      name.value = name.value.replace(/\.[^.]*$/, '') + '.notker'
      notify(t('Composição guardada no projeto. Salve o arquivo para mantê-la.'))
      return true
    })
  }
  function saveFolio(next: Folio) {
    return run(async () => { show(await invoke<View>('project_folio', { folio: next })); return true })
  }
  function projectChange(operation: Record<string, unknown>, focus?:number) {
    return run(async () => {
      const view = await invoke<View>('project_change', { operation })
      show(view)
      if (focus!==undefined && focus!==piece.value){
        piece.value=Math.max(0,Math.min(focus,pages.value.length-1))
        anchor.value=undefined
        select(0)
      }
      if (operation.type === 'convert') name.value = name.value.replace(/\.[^.]*$/, '') + '.notker'
      return true
    })
  }
  /** Acrescenta peças ao fim do grupo e abre a primeira delas. */
  function projectAdd(group: number, command: string, args: Record<string, unknown> = {}) {
    return run(async () => {
      const first = project.value?.slice(0, group + 1).reduce((n, [, count]) => n + count, 0) ?? 0
      const view = await invoke<View | null>(command, { group, ...args })
      if (!view) return false
      const added = view.pages.length - pages.value.length
      show(view)
      if (added > 0) {
        piece.value = first
        anchor.value = undefined
        select(0)
      }
      return added > 0
    })
  }
  /** Canto em branco com os mesmos recursos de uma partitura nova. */
  async function projectBlank(group: number) {
    const first = project.value?.slice(0, group + 1).reduce((n, [, count]) => n + count, 0) ?? 0
    if (!(await projectChange({ type: 'addChant', group }, first))) return false
    starting.value = true
    return true
  }
  function exportCollection() {
    return run(async () => {
      const preferred = readPreferences().scoreFolder
      const folder = await invoke<string | null>('export_collection', {
        name: name.value.replace(/\.[^.]+$/, ''),
        ...(preferred && { folder: preferred }),
      })
      if (folder) notify('GABC exportados para ' + folder)
      return !!folder
    })
  }
  function exportCompatible() {
    return run(async () => {
      const preferred = readPreferences().scoreFolder
      const file = await invoke<string | null>('export_gabc_compatible', {
        name: name.value,
        ...(preferred && { folder: preferred }),
        piece: piece.value,
      })
      if (file) notify('GABC exportado para ' + file + '.')
    })
  }
  function exportLatex(engraving: Engraving) {
    return run(async () => {
      const folder = await invoke<string | null>('export_latex', {
        latex: latexSource(score.value, engraving),
        name: name.value,
        piece: piece.value,
      })
      if (folder) notify('LaTeX e GABC exportados para ' + folder + '.')
    })
  }

  function exportScore(extension: 'svg' | 'png', engraving: Engraving, marks: MaestroDraft[] = []) {
    return run(async () => {
      const { exportData } = await import('./export')
      const data = await exportData(score.value, extension, engraving, marks)
      const pieces = [{ title: score.value.title, index: piece.value }]
      const file = await saveExport(name.value, extension, data, pieces)
      if (file) notify(`Partitura exportada para ${file}.`)
    })
  }

  // Sem `choose`, o Rust grava no arquivo aberto. O mesmo comando no modo
  // automático nunca pede destino nem confirma avisos/conflitos por conta própria.
  function save(target: Format, choose: boolean, automatic = false) {
    if (!editable.value || (automatic && (!savedPath.value || !changed.value || autoSaveBlocked.value))) return
    return run(async () => {
      autoSaving.value = automatic
      try {
        const preferred = readPreferences().scoreFolder
        const result = await invoke<Saved | null>('save_score', {
          format: target,
          name: name.value,
          choose,
          ...(!automatic && preferred && { folder: preferred }),
          ...(automatic && { automatic: true }),
        })
        if (!result) {
          if (automatic) throw 'Salve a partitura manualmente para definir o arquivo de destino.'
          return
        }
        changed.value = false
        starting.value = false
        recoveredDirty.value = false
        recoveredDraft.value = null
        name.value = result.name
        savedPath.value = result.path || undefined
        format.value = target
        autoSaveBlocked.value = ''
        autoSaved.value = automatic
        void refreshRecent()
        if (!automatic) notify(
          result.count === 1
            ? 'Salvo em ' + result.name
            : result.count + ' peças salvas na pasta ' + result.name,
        )
        return true
      } catch (error) {
        if (!automatic) throw error
        autoSaveBlocked.value = t('Salvamento automático pausado.') + ' ' +
          t(String(error)) + ' ' + t('Use Salvar ou Salvar como para continuar.')
        fail(autoSaveBlocked.value)
        return false
      } finally {
        autoSaving.value = false
      }
    })
  }

  // Abertura explícita pelo sistema tem precedência sobre a última sessão.
  // A cópia de recuperação nunca é substituída por uma reabertura automática.
  void run(async () => {
    try {
      const file = await invoke<OpenFile | null>('incoming_file')
      if (file) {
        await open(file)
        if (opened.value) return
      } else if (file === null && start === 'restore' && !recovery.value && !incoming.value) {
        const session = readSession()
        if (session) {
          try {
            const restored = await invoke<Opened>('open_recent', { path: session.path, restoreSession: true })
            adopt(restored)
            restoredSession.value = session
            return
          } catch (error) {
            writeSession()
            fail(t('Não foi possível retomar a última sessão.') + ' ' + String(error))
          }
        }
      }
      welcome.value = start !== 'blank' && file !== undefined && !recovery.value
    } catch (error) {
      fail(String(error))
      welcome.value = start !== 'blank' && !recovery.value
    }
    show(await invoke<View>('start_document', { example: false }))
    starting.value = true
    opened.value++
    void refreshRecent()
  })

  return {
    refreshRecent,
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
    startWithLyrics,
    starting,
    welcome,
    save,
    recent,
    openRecent,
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
    setMetadata,
    eraseElements,
    changeAll,
    select,
    undo,
    notify,
    fail,
    dismiss,
  }
}
