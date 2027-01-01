<script setup lang="ts">
import { t as translate, language } from './i18n'
import { computed, nextTick, onMounted, onBeforeUnmount, ref, shallowRef, watch } from 'vue'
import { Check, Undo2, Search, GitCommitHorizontal } from '@lucide/vue'
import { matchingNotes, notesAt, errorSpan, sourceSelection, type SourceGroup, type Span } from './gabcPositions'
import type { SearchHit } from './gabcSearch'
import type { Range } from './model'
import { shortcutDefaults, type Shortcuts } from './shortcuts'
import GabcSearch from './GabcSearch.vue'
import NeumeDrawing from './NeumeDrawing.vue'
import { musicFields, nabcContext, noteTooltip } from './gabcContext'
import { readUnit } from './nabcEdit'
import { customNeumes, describeNeume } from './neumeNames'
import { traditions, type Tradition } from './nabc'
import { invoke } from './timing'
import { gabcCompletions, type Completion } from './gabcCompletion'

const props = defineProps<{
  text: string
  shortcuts?: Shortcuts
  gitPath?: string
  gitRevision?: number | string
  fonts?: Tradition[]
  groups: SourceGroup[]
  selected: number
  range?: Range
  ready: boolean
  pending: boolean
  applying: boolean
  busy: boolean
  error: string
  converted: boolean
  /** Entrada por teclado: o cursor acompanha a nota escolhida e os parênteses se fecham. */
  entry?: boolean
  /** Só algumas linhas, acima da pauta. */
  compact?: boolean
  /** Grupo da barra selecionada, que recebe o cursor no lugar da nota. */
  barGroup?: number
  /** Arquivo do folheto (index.html ou style.css) em vez da partitura. */
  file?: string
}>()
function actionTitle(label: string, id: string) {
  const key = (props.shortcuts ?? shortcutDefaults)[id]
  return translate(label) + (key ? ' (' + key + ')' : '')
}
const emit = defineEmits<{
  input: [text: string]
  reset: []
  apply: []
  navigate: [range: Range, typed: boolean]
  matches: [notes?: Set<number>]
}>()
const field = ref<HTMLTextAreaElement>()
const mirror = ref<HTMLElement>()
const location = ref('1, coluna 1')
const currentLine = ref(1)
type LineBlame = { state: string; commit: string; author: string; timestamp: number; timezone: string; summary: string }
const blame = ref<LineBlame>()
let blameTimer: ReturnType<typeof setTimeout>
let blameGeneration = 0
function refreshBlame() {
  clearTimeout(blameTimer)
  const generation = ++blameGeneration
  blame.value = undefined
  const path = props.gitPath, text = props.text, line = currentLine.value
  if (!path) return
  blameTimer = setTimeout(async () => {
    try {
      const result = await invoke<LineBlame>('git_line_blame', { path, text, line })
      if (generation === blameGeneration) blame.value = result
    } catch { /* Git é opcional; não interromper a edição. */ }
  }, 280)
}
watch([() => props.gitPath, () => props.text, currentLine, () => props.gitRevision], refreshBlame, { immediate: true })
onMounted(() => window.addEventListener('focus', refreshBlame))
onBeforeUnmount(() => { window.removeEventListener('focus', refreshBlame); clearTimeout(blameTimer); ++blameGeneration })
const blameDate = computed(() => blame.value?.state === 'committed'
  ? new Date(blame.value.timestamp * 1000).toLocaleString(language.value, {
      year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit',
    }) : '')

const badLine = computed(() => Number(props.error.match(/linha (\d+)/i)?.[1]))
const notes = computed(() => props.groups.flatMap((group) => group.notes))
const linked = computed(() =>
  props.ready && !props.pending && !props.applying
    ? sourceSelection(notes.value, props.selected, props.range)
    : undefined,
)
const errorAt = computed(() => errorSpan(props.text, props.error))
const search = ref<InstanceType<typeof GabcSearch>>()
const match = ref<Span>()
const searchResults = shallowRef<SearchHit[]>([])
watch(
  () => props.ready && !props.pending && searchResults.value.length
    ? matchingNotes(props.groups, searchResults.value)
    : undefined,
  notes => emit('matches', notes),
)

const completion = ref<ReturnType<typeof gabcCompletions>>()
const completionIndex = ref(0)
type Diagnostic = {
  range: { start: { line: number; character: number }; end: { line: number; character: number } }
  severity?: number
  message: string
}
const diagnostics = ref<Diagnostic[]>([])
const diagnosticStatus = ref('')
let diagnosticTimer: ReturnType<typeof setTimeout>
let diagnosticGeneration = 0
watch(
  () => props.text,
  (text) => {
    clearTimeout(diagnosticTimer)
    const generation = ++diagnosticGeneration
    diagnostics.value = []
    if (props.file) return
    diagnosticTimer = setTimeout(async () => {
      try {
        const result = await invoke<Diagnostic[]>('gabc_diagnostics', { text })
        if (generation === diagnosticGeneration) {
          diagnostics.value = Array.isArray(result) ? result : []
          diagnosticStatus.value = 'gregorio-lsp'
        }
      } catch (e) {
        if (generation === diagnosticGeneration) diagnosticStatus.value = String(e)
      }
    }, 650)
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  clearTimeout(diagnosticTimer)
  diagnosticGeneration++
})
const byLine = computed(() => {
  const map = new Map<number, Diagnostic[]>()
  for (const d of diagnostics.value) {
    const line = d.range.start.line + 1
    map.set(line, [...(map.get(line) ?? []), d])
  }
  return map
})
function goDiagnostic(d: Diagnostic) {
  const lines = props.text.split('\n')
  const offset = (pos: { line: number; character: number }) =>
    lines.slice(0, pos.line).reduce((n, s) => n + s.length + 1, 0) + pos.character
  selectText([offset(d.range.start), offset(d.range.end)], true)
  const row = mirror.value?.querySelector('[data-line="' + (d.range.start.line + 1) + '"]')
  if (row && field.value)
    field.value.scrollTop +=
      row.getBoundingClientRect().top - field.value.getBoundingClientRect().top - 30
}
async function onPaste(event: ClipboardEvent) {
  const el = field.value
  const pasted = event.clipboardData?.getData('text/plain')
  if (props.file || !el || el.readOnly || !pasted) return
  const whole = /^\s*%%/m.test(pasted)
  const source = whole ? pasted : '%%\n' + pasted
  const marked = musicFields(source).some(
    (f) =>
      f.layer === -1 &&
      /[_.']/.test(source.slice(f.start, f.end).replace(/\[[^\]]*\]|%[^\n]*/g, '')),
  )
  if (!marked) return
  event.preventDefault()
  const previous = props.text
  completion.value = undefined
  const start = el.selectionStart,
    end = el.selectionEnd
  let value = pasted
  if (await invoke<boolean>('offer_clean').catch(() => false)) {
    try {
      const cleaned = await invoke<string>('clean_gabc', { text: source })
      value = whole
        ? cleaned
        : cleaned.replace(/^[\s\S]*?%%[ \t]*\n/, '').trimEnd() + (/\s*$/.exec(pasted)?.[0] ?? '')
    } catch (e) {
      tooltip.value = 'Não foi possível limpar: ' + String(e)
    }
  }
  if (field.value !== el || previous !== props.text) return
  emit('input', props.text.slice(0, start) + value + props.text.slice(end))
  await nextTick()
  selectText([start + value.length, start + value.length], true)
}

function complete(text = props.text) {
  const el = field.value
  if (props.file || !el || el.readOnly) return
  completion.value = gabcCompletions(text, el.selectionStart, el.selectionEnd, props.fonts)
  completionIndex.value = 0
  void nextTick(() =>
    field.value?.closest?.('section')?.querySelector('[role="listbox"]')?.scrollTo?.(0, 0),
  )
}
const tooltip = ref<
  { code: string; font: Tradition; info: ReturnType<typeof describeNeume> } | string
>()
function describeAt(at: number) {
  if (props.file) return
  const f = nabcContext(props.text, at)
  const font = f && (props.fonts ?? (['gregall', 'grelaon'] as Tradition[]))[f.layer]
  if (f && font) {
    const src = props.text.slice(f.start, f.end)
    for (let i = 0; i < src.length;) {
      if (/[ /\x60]/.test(src[i])) {
        i++
        continue
      }
      const unit = readUnit(src, i)
      if (f.start + i <= at && at < f.start + unit.end) {
        let code = unit.code
        const sequence = src.trim()
        if (customNeumes.some((e) => e.name && e.code === sequence && e.font === font))
          code = sequence
        tooltip.value = { code, font, info: describeNeume(font, code) }
        return
      }
      i = unit.end
    }
  }
  tooltip.value = noteTooltip(props.text, at, notes.value)
}
function onInput(event: Event) {
  const el = event.target as HTMLTextAreaElement
  emit('input', el.value)
  if (!(event as InputEvent).isComposing && nabcContext(el.value, el.selectionStart))
    complete(el.value)
  else completion.value = undefined
}
function hoverSource(event: MouseEvent) {
  const root = mirror.value
  if (!root) return
  // O espelho tem as mesmas quebras e métricas da textarea.
  for (const row of root.querySelectorAll('.row')) {
    const rect = row.getBoundingClientRect()
    if (event.clientY < rect.top || event.clientY > rect.bottom) continue
    const line = Number((row as HTMLElement).dataset.line) - 1
    let offset = props.text
      .split('\n')
      .slice(0, line)
      .reduce((n, s) => n + s.length + 1, 0)
    for (const span of row.children) {
      const node = span.firstChild
      if (!node) continue
      const range = document.createRange()
      for (let i = 0; i < (node.textContent?.length ?? 0); i++) {
        range.setStart(node, i)
        range.setEnd(node, i + 1)
        const r = range.getBoundingClientRect()
        if (
          event.clientX >= r.left &&
          event.clientX <= r.right &&
          event.clientY >= r.top &&
          event.clientY <= r.bottom
        ) {
          describeAt(offset + i)
          return
        }
      }
      offset += node.textContent?.length ?? 0
    }
    break
  }
  tooltip.value = undefined
}
async function formatCode() {
  const text = props.text
  try {
    const formatted = await invoke<string>('format_gabc', { text })
    if (field.value && props.text === text && formatted !== text) emit('input', formatted)
  } catch (e) {
    tooltip.value = String(e)
  }
}
async function useCompletion(item: Completion) {
  const c = completion.value
  if (!c) return
  emit('input', props.text.slice(0, c.start) + item.text + props.text.slice(c.end))
  const cursor = c.start + item.caret
  completion.value = undefined
  await nextTick()
  selectText([cursor, cursor], true)
}
/** Fecha os parênteses ao abrir, para a pauta continuar válida enquanto se digita. */
function pair(event: KeyboardEvent) {
  const el = field.value
  if (!props.entry || !el || el.readOnly || event.ctrlKey || event.metaKey || event.altKey)
    return false
  const { selectionStart: start, selectionEnd: end, value } = el
  const empty = value[start - 1] === '(' && value[start] === ')'
  // Dentro de um grupo, ")" sai dele, por cima do que ainda falta, como os campos NABC.
  const inside = value.lastIndexOf('(', start - 1) > value.lastIndexOf(')', start - 1)
  const rest = inside && start ? /^[^()\n]*\)/.exec(value.slice(start)) : null
  if (event.key === ')' && start === end && rest) {
    const out = start + rest[0].length
    el.setSelectionRange(out, out)
  } else if (event.key === '(' && !rest) {
    el.setRangeText('(' + value.slice(start, end) + ')', start, end)
    el.setSelectionRange(start + 1, start + 1)
    emit('input', el.value)
  } else if (event.key === 'Backspace' && start === end && empty) {
    el.setRangeText('', start - 1, start + 1, 'end')
    emit('input', el.value)
  } else return false
  return true
}
function codeKey(event: KeyboardEvent) {
  if (event.isComposing) return
  if (pair(event)) {
    completion.value = undefined
  } else if ((event.ctrlKey || event.metaKey) && (event.code === 'Space' || event.key === ' ')) {
    complete()
  } else if (completion.value && event.key === 'Escape') {
    completion.value = undefined
  } else if (completion.value?.suggestions.length && ['ArrowUp', 'ArrowDown'].includes(event.key)) {
    const n = completion.value.suggestions.length
    completionIndex.value = (completionIndex.value + (event.key === 'ArrowUp' ? -1 : 1) + n) % n
    void nextTick(() =>
      field.value
        ?.closest?.('section')
        ?.querySelector('[aria-selected="true"][role="option"]')
        ?.scrollIntoView?.({ block: 'nearest' }),
    )
  } else if (completion.value?.suggestions.length && ['Tab', 'Enter'].includes(event.key)) {
    void useCompletion(completion.value.suggestions[completionIndex.value])
  } else {
    completion.value = undefined
    return
  }
  event.preventDefault()
  event.stopPropagation()
}
const status = computed(
  () =>
    props.error ||
    (props.applying
      ? 'Aplicando…'
      : !props.ready
        ? 'Carregando…'
        : props.pending
          ? 'Alterações pendentes'
          : 'Sincronizado'),
)

// O realce só trata a aparência. O parser Rust decide o que pode virar partitura.
/** HTML e CSS: só comentários, marcas e textos entre aspas. */
function plainLines() {
  const tokens = /<!--.*?(?:-->|$)|\/\*.*?(?:\*\/|$)|"[^"]*"|<\/?[\w-]+|\/?>|[^<"\/>]+|./g
  const mark = match.value
  let offset = 0
  return props.text.split('\n').map((line) => {
    const base = offset
    offset += line.length + 1
    return Array.from(line.matchAll(tokens), (token) => {
      const [text] = token
      const start = base + token.index
      let kind = /^(<!--|\/\*)/.test(text) ? 'comment' : text.startsWith('"') ? 'value' : ''
      if (/^(<[\w\/]|\/?>)/.test(text)) kind = 'key'
      if (mark && start < mark[1] && start + text.length > mark[0]) kind += ' match'
      return { kind, text }
    })
  })
}
const lines = computed(() => {
  if (props.file) return plainLines()
  let header = true
  let music = false
  let offset = 0
  const mark = match.value ?? errorAt.value ?? linked.value
  return props.text.split('\n').map((line) => {
    const base = offset
    offset += line.length + 1
    if (header && /^\s*%%+\s*$/.test(line)) {
      header = false
      return [
        {
          kind:
            match.value && match.value[0] >= base && match.value[0] < base + line.length
              ? 'delimiter match'
              : 'delimiter',
          text: line,
        },
      ]
    }
    const parts = []
    const tokens = header
      ? /^(?:\s*[\w-]+\s*:|\s*#.*)|%.*|[^%]+/g
      : /\$.|%.*|\[[^\]]*\]|<[a-zA-Z/][^<>()]*>|[()]|[^()$%[<]+|./gu
    for (const token of line.matchAll(tokens)) {
      const [text] = token
      let kind = ''
      if (text.startsWith('%') || (header && text.trimStart().startsWith('#'))) kind = 'comment'
      else if (header) kind = text.endsWith(':') ? 'key' : 'value'
      else if (text === '(' || text === ')') {
        music = text === '('
        kind = 'delimiter'
      } else if (text.startsWith('[') || (text.startsWith('<') && text.length > 1)) kind = 'tag'
      else if (music) kind = 'music'
      const start = base + token.index
      if (!mark || start >= mark[1] || start + text.length <= mark[0]) {
        parts.push({ kind, text })
        continue
      }
      const left = Math.max(0, mark[0] - start)
      const right = Math.min(text.length, mark[1] - start)
      if (left) parts.push({ kind, text: text.slice(0, left) })
      parts.push({
        kind: kind + (match.value ? ' match' : errorAt.value ? ' problem' : ' linked'),
        text: text.slice(left, right),
      })
      if (right < text.length) parts.push({ kind, text: text.slice(right) })
    }
    return parts
  })
})
function sync() {
  const el = field.value
  if (!el || !mirror.value) return
  mirror.value.style.width = el.clientWidth + 'px'
  mirror.value.style.transform = 'translateY(' + -el.scrollTop + 'px)'
}
function position() {
  const el = field.value
  if (!el) return
  const before = props.text.slice(0, el.selectionStart)
  const column = Array.from(before.slice(before.lastIndexOf('\n') + 1)).length + 1
  describeAt(Math.max(0, el.selectionStart - 1))
  currentLine.value = before.split('\n').length
  location.value = currentLine.value + ', coluna ' + column
}
function clickSource() {
  completion.value = undefined
  followCursor()
}
function followCursor(typed = false) {
  position()
  const el = field.value
  if (!el || !props.ready || props.pending || props.busy) return
  const range = notesAt(props.groups, el.selectionStart, el.selectionEnd, typed)
  if (range) emit('navigate', range, typed)
}
function onSelect() {
  if (document.activeElement === field.value) followCursor()
}
function onKeyup(event: KeyboardEvent) {
  if (
    [
      'ArrowLeft',
      'ArrowRight',
      'ArrowUp',
      'ArrowDown',
      'Home',
      'End',
      'PageUp',
      'PageDown',
    ].includes(event.key)
  )
    followCursor()
  else position()
}
function reveal(selector: string) {
  const el = field.value
  const mark = mirror.value?.querySelector(selector)
  if (!el || !mark) return
  const rect = mark.getBoundingClientRect()
  const view = el.getBoundingClientRect()
  if (rect.top < view.top || rect.bottom > view.bottom)
    el.scrollTop += rect.top - view.top - view.height / 3
}
function selectText(span: Span, focus = false) {
  const el = field.value
  if (!el) return
  if (focus) el.focus()
  el.setSelectionRange(...span)
  position()
}
async function gotoError() {
  if (search.value?.visible) {
    search.value.close()
    await nextTick()
  }
  if (!errorAt.value) return
  selectText(errorAt.value, true)
  reveal('.problem')
  if (!mirror.value?.querySelector('.problem')) reveal('.invalid')
}
async function goToMatch(span?: Span) {
  match.value = span
  if (!span) return
  await nextTick()
  if (match.value?.[0] !== span[0] || match.value[1] !== span[1]) return
  selectText(span)
  reveal('.match')
  followCursor()
}
function openSearch(replace = false) {
  const el = field.value
  if (!el) return
  const selected =
    document.activeElement === el ? props.text.slice(el.selectionStart, el.selectionEnd) : ''
  search.value?.open(replace, selected.includes('\n') ? '' : selected, el.selectionStart)
}
function nextMatch(back = false) { search.value?.next(back) }
function closeSearchOnEscape(event: KeyboardEvent) {
  if (event.key !== 'Escape' || !search.value?.visible) return
  search.value.close()
  event.preventDefault()
  event.stopPropagation()
  return true
}
// Um gesto no SVG pode cancelar o foco padrão do navegador.
function leaveCode() {
  completion.value = undefined
  if (search.value?.visible) search.value.close()
  field.value?.blur()
}
/** Põe o cursor depois da nota ou da barra escolhida, pronto para digitar. */
function enter() {
  const el = field.value
  if (!el || !props.ready) return
  const bar = props.barGroup === undefined ? undefined : props.groups[props.barGroup]
  const last = props.groups.at(-1)
  // Sem notas, a música entra antes da barra final.
  const at = bar
    ? bar.end - 1
    : (linked.value?.[1] ?? (last && !last.notes.length ? last.lyric[0] : props.text.length))
  selectText([at, at], true)
  el.scrollTop = 0
  reveal('.linked')
}
/** Insere no lugar do cursor, mesmo que o foco tenha saído do editor. */
function insert(text: string) {
  const el = field.value
  if (!el) return
  const start = el.selectionStart
  const before = start && props.text[start - 1] !== '\n' ? '\n' : ''
  const added = before + text + '\n'
  emit('input', props.text.slice(0, start) + added + props.text.slice(el.selectionEnd))
  void nextTick(() => selectText([start + added.length, start + added.length], true))
}
defineExpose({ insert, closeSearchOnEscape, openSearch, formatCode, nextMatch, leaveCode, enter })
function sheetSelection() {
  if (props.entry) {
    const { activeElement } = document
    const writing =
      activeElement === field.value ||
      activeElement instanceof HTMLInputElement ||
      activeElement instanceof HTMLTextAreaElement ||
      activeElement instanceof HTMLSelectElement
    if (!writing && linked.value) enter()
    return
  }
  if (!linked.value || document.activeElement === field.value || search.value?.visible) return
  selectText(linked.value)
  reveal('.linked')
}
watch(linked, async () => {
  await nextTick()
  sheetSelection()
})
watch(
  () => props.pending,
  async (pending, wasPending) => {
    if (wasPending && !pending && document.activeElement === field.value) {
      await nextTick()
      followCursor(true)
    }
  },
)
watch(
  () => props.entry && props.ready,
  async (ready) => {
    await nextTick()
    if (ready) enter()
  },
  { immediate: true },
)
let resize: ResizeObserver | undefined
onMounted(() => {
  if (typeof ResizeObserver !== 'undefined') {
    resize = new ResizeObserver(sync)
    resize.observe(field.value!)
  }
  sync()
  sheetSelection()
})
onBeforeUnmount(() => {
  resize?.disconnect()
  emit('matches')
})
watch(
  () => props.text,
  async (text, old) => {
    match.value = undefined
    const el = field.value
    const at = el?.selectionStart ?? 0
    const external = !!el && el.value !== text
    await nextTick()
    // Desfazer troca o texto inteiro, e o navegador levaria o cursor para o fim.
    if (external && document.activeElement === el) {
      let same = 0
      while (same < at && text[same] === old[same]) same++
      const caret = same === at ? at : Math.max(same, text.length - (old.length - at))
      el.setSelectionRange(caret, caret)
    }
    sync()
    position()
  },
)
</script>

<template>
  <section class="code sc-panel" :class="{ compact }" :aria-label="file ?? translate('Editor GABC')">
    <div v-if="!compact" class="sc-panel__head">
      <h2 class="sc-panel__title">{{ file ?? 'GABC' }}</h2>
      <span
        v-if="converted"
        class="sc-badge"
        :title="translate('A formatação é gerada a partir do GLY')"
        >{{ translate('Peça do GLY') }}</span
      >
      <div class="actions">
        <slot name="actions" />
        <button v-if="!file" class="sc-btn" :disabled="!ready || busy" :title="actionTitle('Formatar', 'code.format')" @click="formatCode">
          {{ translate('Formatar') }}
        </button>
        <button
          class="sc-btn sc-btn--icon"
          :title="actionTitle('Localizar no GABC', 'code.find')"
          :aria-label="translate('Localizar no GABC')"
          @click="openSearch()"
        >
          <Search />
        </button>
        <button
          v-if="pending"
          class="sc-btn"
          :title="translate('Restaurar a última versão válida')"
          :disabled="busy"
          @click="emit('reset')"
        >
          <Undo2 />{{ translate('Reverter') }}
        </button>
        <button
          v-if="pending"
          class="sc-btn sc-btn--filled"
          :title="translate('Aplicar (Ctrl+Enter)')"
          :disabled="busy"
          @click="emit('apply')"
        >
          <Check />{{ translate('Aplicar') }}
        </button>
      </div>
    </div>
    <GabcSearch
      ref="search"
      :text="text"
      :shortcuts="shortcuts"
      :disabled="!ready || (busy && !applying)"
      @match="goToMatch"
      @hits="searchResults = $event"
      @edit="emit('input', $event)"
      @close="field?.focus()"
    />
    <div class="source">
      <pre
        ref="mirror"
        aria-hidden="true"
      ><span v-for="(line, i) of lines" :key="i" class="row" :class="{ invalid: i+1 === badLine || byLine.get(i+1)?.some(d=>d.severity===1), warning: byLine.has(i+1) }" :data-line="i+1"><span v-for="(token,k) in line" :key="k" :class="token.kind">{{ token.text }}</span></span></pre>
      <textarea
        ref="field"
        :aria-label="file ?? translate('Código GABC')"
        :aria-invalid="!!error"
        :value="text"
        :readonly="!ready || (busy && !applying)"
        spellcheck="false"
        autocorrect="off"
        autocapitalize="off"
        @input="onInput"
        @paste="onPaste"
        @mousemove="hoverSource"
        @mouseleave="tooltip = undefined"
        @scroll="sync"
        @select="onSelect"
        @keydown="codeKey"
        @keyup="onKeyup"
        @click="clickSource"
      />
    </div>
    <div
      v-if="completion"
      class="completion"
      role="listbox"
      :aria-label="translate('Sugestões GABC')"
    >
      <small>{{ translate('Autocompletar · Ctrl+Espaço · Enter ou Tab') }}</small>
      <button
        v-for="(item, i) in completion.suggestions"
        :key="item.label"
        :aria-selected="i === completionIndex"
        :title="item.name"
        role="option"
        @mousedown.prevent
        @click="useCompletion(item)"
      >
        <NeumeDrawing v-if="item.font" :font="item.font" :code="item.text" />
        <span
          >{{ translate(item.label) }} <small v-if="item.name">{{ item.name }}</small></span
        >
      </button>
      <small v-if="!completion.suggestions.length">{{ translate('Nenhuma sugestão.') }}</small>
    </div>
    <div v-if="diagnostics.length" class="diagnostic-list">
      <button
        v-for="(d, i) in diagnostics"
        :key="i"
        @click="goDiagnostic(d)"
        :class="{ danger: d.severity === 1 }"
      >
        {{ translate(d.severity === 1 ? 'Erro' : 'Aviso') }} · {{ d.range.start.line + 1 }}:{{
          d.range.start.character + 1
        }}
        — {{ d.message }}
      </button>
    </div>
    <div v-if="tooltip" class="neume-tooltip" role="status">
      <template v-if="typeof tooltip === 'string'">{{ tooltip }}</template>
      <template v-else>
        <NeumeDrawing :font="tooltip.font" :code="tooltip.code" />
        <div>
          <strong>{{ tooltip.info.name }}</strong> · {{ tooltip.code }} ·
          {{ translate(traditions[tooltip.font]) }}<br />
          {{ tooltip.info.family
          }}<template v-if="tooltip.info.meaning">
            · {{ translate(tooltip.info.meaning) }}</template
          >
          <div v-if="tooltip.info.parts.length > 1">
            {{ translate('Partes') }}: {{ tooltip.info.parts.join(' + ') }}
          </div>
          <div v-if="tooltip.info.signs.length">
            {{ translate('Sinais') }}: {{ tooltip.info.signs.join(', ') }}
          </div>
          <small>{{ translate(tooltip.info.source) }}</small>
        </div>
      </template>
    </div>
    <div v-if="blame && (blame.state === 'committed' || blame.state === 'uncommitted')" class="line-blame"
      :title="blame.state === 'committed' ? [blame.author, blameDate, blame.commit, blame.summary, 'UTC' + blame.timezone].join(' · ') : translate('Linha ainda sem commit')">
      <GitCommitHorizontal :size="14" />
      <small>{{ translate('Linha') }} {{ currentLine }}</small>
      <template v-if="blame.state === 'committed'">
        <strong>{{ blame.author }}</strong><small>{{ blameDate }}</small><code>{{ blame.commit.slice(0, 8) }}</code>
        <span class="blame-summary">{{ blame.summary }}</span>
      </template>
      <small v-else>{{ translate('Linha ainda sem commit') }}</small>
    </div>
    <div class="state" :class="{ error }" role="status">
      <button v-if="badLine" @click="gotoError" :title="translate('Ir para a linha')">
        {{ translate(status) }}
      </button>
      <span v-else>{{ translate(status) }}</span>
      <span v-if="!error">{{ translate('Linha') }} {{ location }}</span>
      <small v-if="diagnosticStatus" :title="diagnosticStatus">{{
        diagnosticStatus === 'gregorio-lsp' ? diagnosticStatus : translate('LSP indisponível')
      }}</small>
      <button
        v-if="compact"
        :title="translate('Restaurar a última versão válida')"
        :disabled="busy"
        @click="emit('reset')"
      >
        <Undo2 />{{ translate('Reverter') }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.code {
  flex: 1;
  margin: 12px;
}
.code.split {
  flex: 0 0 var(--code-width, 35%);
  margin-left: 0;
}
.code.compact {
  flex: 1 0 100%;
  margin: 4px 0 2px;
}
.compact .source {
  flex: none;
  height: 76px;
}
.compact .state {
  padding-block: 4px;
}
.diagnostic-list {
  max-height: 100px;
  overflow: auto;
  display: flex;
  flex-direction: column;
  align-items: stretch;
}
.diagnostic-list button {
  text-align: left;
  padding: 4px 8px;
  font-size: 12px;
}
.row.warning::before {
  content: '⚠ ' attr(data-line);
  color: var(--warning);
  font-weight: bold;
}
.row.warning.invalid::before {
  content: '● ' attr(data-line);
  color: var(--danger);
}
.neume-tooltip {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px;
  border-top: 1px solid var(--rule-soft);
  font-size: 12px;
}
.completion {
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  max-height: 200px;
  overflow: auto;
  border-top: 1px solid var(--rule-soft);
  padding: 6px;
  gap: 1px;
}
.completion button {
  justify-content: flex-start;
  font: 13px/18px var(--font-mono);
  padding: 5px 8px;
}
.completion button[aria-selected='true'] {
  background: var(--rubric);
  color: var(--on-rubric);
}
.completion small {
  padding: 2px 8px;
  color: var(--ink-muted);
}
.sc-panel__head {
  flex: none;
}
.sc-panel__head > span {
  margin-right: auto;
}
.actions {
  display: flex;
  align-items: center;
  gap: 4px;
}
.line-blame {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px 8px;
  padding: 5px 10px;
  border-top: 1px solid var(--rule-soft);
  color: var(--ink-muted);
  font-size: 12px;
}
.line-blame strong { color: var(--ink); }
.blame-summary { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; min-width: 0; }
.state {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  flex-shrink: 0;
  gap: 8px;
  padding: 7px 14px;
  border-top: 1px solid var(--rule-soft);
  color: var(--ink-muted);
  font-size: 12px;
}
.error {
  color: var(--rubric-soft);
  background: var(--rubric-wash);
}
.error button {
  text-align: left;
  overflow-wrap: anywhere;
}
.error button:hover {
  text-decoration: underline;
}
.source {
  flex: 1;
  min-height: 0;
  position: relative;
  overflow: hidden;
  border-top: 1px solid var(--rule-soft);
}
textarea,
pre {
  position: absolute;
  inset: 0;
  width: 100%;
  padding: 14px 13px 36px 52px;
  margin: 0;
  border: 0;
  font: 14px/23px var(--font-mono);
  font-variant-ligatures: none;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  word-break: normal;
  tab-size: 2;
  letter-spacing: normal;
}
pre {
  height: max-content;
  pointer-events: none;
  color: var(--ink);
}
textarea {
  height: 100%;
  resize: none;
  background: transparent;
  color: transparent;
  caret-color: var(--ink);
  overflow: auto;
  user-select: text;
}
textarea:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: -2px;
}
textarea::selection {
  background: color-mix(in srgb, var(--lapis) 30%, transparent);
  color: transparent;
}
.row {
  display: block;
  position: relative;
  min-height: 23px;
}
.row::before {
  content: attr(data-line);
  position: absolute;
  right: calc(100% + 14px);
  white-space: nowrap;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 23px;
}
.linked {
  background: var(--rubric-wash);
  box-shadow: 0 0 0 1px var(--rubric);
  border-radius: 2px;
}
.row .match {
  background: var(--orpiment-wash);
  box-shadow: 0 0 0 1px var(--orpiment);
  color: var(--ink);
}
.problem {
  text-decoration: underline wavy var(--danger);
  background: var(--rubric-wash);
}
.invalid {
  background: var(--rubric-wash);
}
.invalid::before {
  color: var(--danger);
}
.key,
.delimiter {
  color: var(--murex);
}
.value {
  color: var(--warning);
}
.music {
  color: var(--lapis);
}
.comment {
  color: var(--ink-muted);
}
.tag {
  color: var(--minium);
}
</style>
