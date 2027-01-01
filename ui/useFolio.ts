/** Estado dos arquivos do folheto: o código é gravado no projeto enquanto se
 * digita, como o GABC, e a prévia é o próprio PDF que será exportado. */
import { computed, onScopeDispose, ref, shallowRef, watch, type Ref } from 'vue'
import { invoke } from './timing'
import type { BookletEntry } from './booklet'
import type { Engraving } from './engraving'
import { base64 } from './export'
import { chantDirective, chantName, composeFolio, defaultFolio, type Folio } from './folioCompose'
import { t } from './i18n'
import type { Score } from './model'
import { imageUrl } from './reference'

type Options = {
  folio: Ref<Folio | undefined>
  scores: Ref<Score[]>
  booklet: Ref<BookletEntry[]>
  engraving: Ref<Engraving>
  name: Ref<string>
  ids: Ref<string[]>
  opened: Ref<number>
  busy: Ref<boolean>
  save: (folio: Folio) => Promise<unknown>
}

/** Papel e margem em CSS, antes do estilo do projeto, que pode substituí-los. */
function printable(html: string, { paper, margin }: Folio) {
  return html.replace('<style>', `<style>@page{size:${paper};margin:${margin}mm}@media screen{html{background:#fff}body{margin:${margin}mm auto}}</style>\n<style>`)
}

export function useFolio(options: Options) {
  const file = ref<'index.html' | 'style.css'>()
  const draft = ref<Folio>()
  const error = ref('')
  const status = ref('')
  const composing = ref(false)
  const includeSource = ref(false)
  const pdf = shallowRef<{ bytes: Blob; source: string }>()
  // Só o WebKitGTK gera o PDF direto. Nos demais, a prévia é o HTML corrido e o
  // PDF sai pelo diálogo de impressão do sistema.
  const viaDialog = /Windows|Macintosh/.test(typeof navigator === 'undefined' ? '' : navigator.userAgent)
  const page = shallowRef<{ url: string; source: string }>()
  let version = 0
  let timer: ReturnType<typeof setTimeout> | undefined
  let dirty = false

  /** O que a prévia precisa refletir: código, cantos e gravura. */
  const source = computed(() =>
    JSON.stringify([draft.value, options.scores.value, options.booklet.value, options.engraving.value, options.ids.value]),
  )
  const outdated = computed(() => (viaDialog ? page : pdf).value?.source !== source.value)
  const assets = computed(() => (draft.value ?? options.folio.value)?.assets ?? {})

  function cancel() {
    clearTimeout(timer)
    timer = undefined
  }
  function reset() {
    cancel()
    dirty = false
    draft.value = undefined
    file.value = undefined
    pdf.value = page.value = undefined
    error.value = status.value = ''
  }
  watch(options.opened, reset)
  // Desfazer e refazer trocam o folheto guardado; o que se digita prevalece.
  watch(options.folio, (next) => {
    if (!dirty && file.value)
      draft.value = { ...(next ?? defaultFolio(options.scores.value, options.ids.value)) }
  })
  onScopeDispose(cancel)

  /** Grava o rascunho. Espera uma operação em andamento em vez de perdê-lo. */
  async function flush() {
    cancel()
    for (let i = 0; dirty && options.busy.value && i < 100; i++)
      await new Promise((resolve) => setTimeout(resolve, 50))
    if (!dirty || !draft.value) return true
    const written = { ...draft.value }
    dirty = false
    if (await options.save(written)) return true
    dirty = true
    return false
  }
  function change(patch: Partial<Folio>) {
    if (!draft.value) return
    draft.value = { ...draft.value, ...patch }
    dirty = true
    status.value = ''
    cancel()
    timer = setTimeout(() => void flush(), 700)
  }

  /** Os IDs nascem na primeira gravação; o modelo inicial já os usa. */
  async function prepare() {
    if (draft.value) return true
    let folio = options.folio.value
    if (!folio) {
      const empty = { ...defaultFolio([]), html: '' }
      if (!(await options.save(empty))) return false
      folio = defaultFolio(options.scores.value, options.ids.value)
      if (!(await options.save(folio))) return false
    }
    draft.value = { ...folio }
    return true
  }
  async function open(next: string) {
    if (next !== 'index.html' && next !== 'style.css') return false
    if (!(await prepare())) return false
    file.value = next
    return true
  }
  /** Texto que insere o canto da peça no folheto. */
  function directive(piece: number) {
    const id = options.ids.value[piece]
    return id ? chantDirective(options.scores.value[piece], id) : ''
  }
  function close() {
    void flush()
    file.value = undefined
  }

  async function addImage(image: File) {
    error.value = ''
    if (!['image/png', 'image/jpeg'].includes(image.type) || image.size > 4 * 1024 * 1024) {
      error.value = 'Escolha uma imagem PNG ou JPEG de até 4 MB.'
      await open(file.value ?? 'index.html')
      return
    }
    const data = await imageUrl(image)
    if (!(await open(file.value ?? 'index.html'))) return
    const assets = { ...draft.value!.assets }
    const clean = image.name.replace(/[^\p{L}\p{N}._-]+/gu, '-').slice(-100) || 'imagem.png'
    let name = clean
    for (let i = 2; Object.hasOwn(assets, name); i++) name = i + '-' + clean
    assets[name] = data
    change({ assets })
    status.value = `<img src="${name}" alt="">`
  }
  async function removeImage(name: string) {
    if (!(await open(file.value ?? 'index.html'))) return
    const assets = { ...draft.value!.assets }
    delete assets[name]
    change({ assets })
  }

  /** Devolve o PDF atual; `undefined` quando o código ainda não compõe. */
  async function compose() {
    if (composing.value || !draft.value) return
    composing.value = true
    const current = source.value
    try {
      const folio = draft.value
      const html = await composeFolio(
        folio,
        options.scores.value,
        options.booklet.value,
        options.engraving.value,
        options.ids.value,
      )
      if (viaDialog) {
        const url = await invoke<string>('folio_page', { html: printable(html, folio) })
        page.value = { url: url + '?v=' + ++version, source: current }
        error.value = ''
        return
      }
      const bytes = await invoke<ArrayBuffer>('folio_pdf', {
        html,
        paper: folio.paper,
        margin: folio.margin,
      })
      pdf.value = { bytes: new Blob([bytes], { type: 'application/pdf' }), source: current }
      error.value = ''
    } catch (reason) {
      error.value = reason instanceof Error ? reason.message : String(reason)
    } finally {
      composing.value = false
    }
  }

  async function printDialog() {
    if (!page.value || outdated.value || !(await flush())) return
    try {
      await invoke('folio_print_dialog')
    } catch (reason) {
      error.value = String(reason)
    }
  }

  async function exportPdf() {
    const current = pdf.value
    if (!current || outdated.value || !(await flush())) return
    try {
      const written = await invoke<string | null>('export_score', {
        name: options.name.value.replace(/\.[^.]*$/, '') + '.pdf',
        extension: 'pdf',
        data: await base64(current.bytes),
        origin: {
          author: '',
          embedSource: includeSource.value,
          pieces: options.scores.value.map((score, index) => ({ title: chantName(score), index })),
        },
      })
      if (written) status.value = t('PDF exportado:') + ' ' + written
    } catch (reason) {
      error.value = String(reason)
    }
  }

  return {
    file, draft, error, status, composing, includeSource, pdf, source, outdated, assets,
    open, close, change, flush, directive, addImage, removeImage, compose, exportPdf, viaDialog, page, printDialog,
  }
}

export type FolioFiles = ReturnType<typeof useFolio>
