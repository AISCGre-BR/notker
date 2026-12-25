<script setup lang="ts">
import { computed, nextTick, onMounted, onBeforeUnmount, ref, watch } from 'vue'
import { Check, CodeXml, Undo2, Search } from '@lucide/vue'
import { notesAt, errorSpan, sourceSelection, type SourceGroup, type Span } from './gabcPositions'
import type { Range } from './model'
import GabcSearch from './GabcSearch.vue'
import { gabcCompletions, type Completion } from './gabcCompletion'

const props = defineProps<{
  text: string
  groups: SourceGroup[]
  selected: number
  range?: Range
  ready: boolean
  pending: boolean
  applying: boolean
  busy: boolean
  error: string
  converted: boolean
}>()
const emit = defineEmits<{
  input: [text: string]
  reset: []
  apply: []
  navigate: [range: Range]
}>()
const field = ref<HTMLTextAreaElement>()
const mirror = ref<HTMLElement>()
const location = ref('1, coluna 1')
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
const completion = ref<ReturnType<typeof gabcCompletions>>()
const completionIndex = ref(0)
function complete() {
  const el = field.value
  if (!el || el.readOnly) return
  completion.value = gabcCompletions(props.text, el.selectionStart, el.selectionEnd)
  completionIndex.value = 0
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
function codeKey(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key === ' ') {
    complete()
  } else if (completion.value && event.key === 'Escape') {
    completion.value = undefined
  } else if (completion.value?.suggestions.length && ['ArrowUp', 'ArrowDown'].includes(event.key)) {
    const n = completion.value.suggestions.length
    completionIndex.value = (completionIndex.value + (event.key === 'ArrowUp' ? -1 : 1) + n) % n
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
const lines = computed(() => {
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
  location.value = before.split('\n').length + ', coluna ' + column
}
function followCursor(typed = false) {
  position()
  const el = field.value
  if (!el || !props.ready || props.pending || props.busy) return
  const range = notesAt(props.groups, el.selectionStart, el.selectionEnd, typed)
  if (range) emit('navigate', range)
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
function shortcut(event: KeyboardEvent) {
  const key = event.key.toLowerCase()
  if ((event.ctrlKey || event.metaKey) && (key === 'f' || key === 'h')) openSearch(key === 'h')
  else if (key === 'f3') search.value?.next(event.shiftKey)
  else if (key === 'escape' && search.value?.visible) search.value.close()
  else return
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
defineExpose({ shortcut, leaveCode })
function sheetSelection() {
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
let resize: ResizeObserver | undefined
onMounted(() => {
  if (typeof ResizeObserver !== 'undefined') {
    resize = new ResizeObserver(sync)
    resize.observe(field.value!)
  }
  sync()
  sheetSelection()
})
onBeforeUnmount(() => resize?.disconnect())
watch(
  () => props.text,
  async () => {
    match.value = undefined
    await nextTick()
    sync()
    position()
  },
)
</script>

<template>
  <section class="code" aria-label="Editor GABC">
    <div class="code-bar">
      <CodeXml :size="16" /><strong>GABC</strong>
      <span v-if="converted" title="A formatação é gerada a partir do GLY">Peça do GLY</span>
      <div class="actions">
        <button
          title="Localizar no GABC (Ctrl+F)"
          aria-label="Localizar no GABC"
          @click="openSearch()"
        >
          <Search :size="15" />
        </button>
        <button
          v-if="pending"
          title="Restaurar a última versão válida"
          :disabled="busy"
          @click="emit('reset')"
        >
          <Undo2 :size="14" />Reverter
        </button>
        <button v-if="pending" title="Aplicar (Ctrl+Enter)" :disabled="busy" @click="emit('apply')">
          <Check :size="14" />Aplicar
        </button>
      </div>
    </div>
    <GabcSearch
      ref="search"
      :text="text"
      :disabled="!ready || (busy && !applying)"
      @match="goToMatch"
      @edit="emit('input', $event)"
      @close="field?.focus()"
    />
    <div class="source">
      <pre
        ref="mirror"
        aria-hidden="true"
      ><span v-for="(line, i) of lines" :key="i" class="row" :class="{ invalid: i+1 === badLine }" :data-line="i+1"><span v-for="(token,k) in line" :key="k" :class="token.kind">{{ token.text }}</span></span></pre>
      <textarea
        ref="field"
        aria-label="Código GABC"
        :aria-invalid="!!error"
        :value="text"
        :readonly="!ready || (busy && !applying)"
        spellcheck="false"
        autocorrect="off"
        autocapitalize="off"
        @input="emit('input', ($event.target as HTMLTextAreaElement).value)"
        @scroll="sync"
        @select="onSelect"
        @keydown="codeKey"
        @keyup="onKeyup"
        @click="followCursor()"
      />
    </div>
    <div v-if="completion" class="completion" role="listbox" aria-label="Sugestões GABC">
      <small>Autocompletar · Ctrl+Espaço · Enter ou Tab</small>
      <button
        v-for="(item, i) in completion.suggestions"
        :key="item.label"
        :aria-selected="i === completionIndex"
        role="option"
        @mousedown.prevent
        @click="useCompletion(item)"
      >
        {{ item.label }}
      </button>
      <small v-if="!completion.suggestions.length">Nenhuma sugestão.</small>
    </div>
    <div class="state" :class="{ error }" role="status">
      <button v-if="badLine" @click="gotoError" title="Ir para a linha">{{ status }}</button>
      <span v-else>{{ status }}</span>
      <span v-if="!error">Linha {{ location }}</span>
    </div>
  </section>
</template>

<style scoped>
.completion {
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  max-height: 200px;
  overflow: auto;
  background: #252d38;
  padding: 6px 12px;
  gap: 2px;
}
.completion button {
  justify-content: flex-start;
  font-family: monospace;
  padding: 5px;
}
.completion button[aria-selected='true'] {
  background: #345480;
}
.completion small {
  color: #b7c4d5;
}
.code-bar,
.actions,
.state,
button {
  display: flex;
  align-items: center;
  gap: 7px;
}
.code-bar,
.state {
  padding: 7px 12px;
  color: #b7c4d5;
  background: #262a32;
  font-size: 12px;
}
.code-bar {
  min-height: 39px;
  flex-shrink: 0;
  flex-wrap: wrap;
}
.code-bar strong,
.code-bar svg {
  color: #9bc4ff;
}
.actions {
  margin-left: auto;
  flex-wrap: wrap;
}
button {
  color: #dfeaff;
  padding: 4px 6px;
  font-size: 12px;
}
.actions button:last-child:not(:only-child) {
  background: #345480;
}
.state {
  justify-content: space-between;
  flex-wrap: wrap;
  flex-shrink: 0;
}
.error,
.error button {
  color: #ffbab4;
  background: #422c32;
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
  background: #1b1e24;
}
textarea,
pre {
  position: absolute;
  inset: 0;
  width: 100%;
  padding: 14px 13px 36px 52px;
  margin: 0;
  border: 0;
  font:
    14px/23px 'JetBrains Mono',
    'DejaVu Sans Mono',
    monospace;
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
  color: #f2ece2;
}
textarea {
  height: 100%;
  resize: none;
  background: transparent;
  color: transparent;
  caret-color: #fff;
  overflow: auto;
  user-select: text;
}
textarea:focus-visible {
  outline: 1px solid #6699d8;
  outline-offset: -1px;
}
textarea::selection {
  background: #538de566;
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
  color: #8996aa;
  font-size: 12px;
  line-height: 23px;
}
.linked {
  background: #2d5182;
  border-radius: 2px;
}
.row .match {
  background: #ffd16c;
  color: #16181b;
}
.problem {
  text-decoration: underline wavy #ff9086;
  background: #a54242;
}
.invalid {
  background: #ac494336;
}
.invalid::before {
  color: #ffb0a9;
}
.key,
.delimiter {
  color: #e4a7ff;
}
.value {
  color: #f6cf91;
}
.music {
  color: #8ad6f7;
}
.comment {
  color: #93b99b;
}
.tag {
  color: #debc89;
}
</style>
