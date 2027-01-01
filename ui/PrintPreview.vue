<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, nextTick, onMounted, reactive, ref, shallowRef, watch } from 'vue'
import { invoke } from './timing'
import {
  ArrowUp,
  ArrowDown,
  ChevronLeft,
  ChevronRight,
  Download,
  Printer,
  X,
  Plus,
} from '@lucide/vue'
import PrintPage from './PrintPage.vue'
import { bookletImage, type BookletBlock, type BookletBlocks, type BookletEntry } from './booklet'
import type { MaestroMark } from './maestro'
import { paginate, printDefaults } from './pagination'
import { glySupport, type Score } from './model'
import type { Engraving } from './engraving'
import { saveExport, type Attached } from './provenance'

const props = defineProps<{ scores: Score[]; indices?: number[]; piece: number; name: string; engraving: Engraving; maestro?: MaestroMark[][]; initialBooklet?: BookletEntry[] }>()
const maestroOutput = defineModel<boolean>('maestroOutput',{default:false})
const markMap = computed(()=>new Map(props.scores.map((score,i)=>[score,maestroOutput.value?(props.maestro?.[i]??[]).filter(m=>m.active).map(m=>m.draft):[]])))
const emit = defineEmits<{ close: [] }>()
const panel = ref<HTMLElement>()
const stack = ref<HTMLElement>()
const items = shallowRef(props.indices?.map(i=>props.scores[i]).filter(Boolean) ?? [props.scores[props.piece]])
/** O GABC das peças que vieram de outros arquivos. */
const attached = new Map<Score, string>()
const paper = reactive(printDefaults(props.engraving))
const format = ref('A4')
const page = ref(1)
const breaks = reactive(new Set<string>())
const selected = ref('')
const initialScores = [...props.scores]
const booklet = shallowRef<BookletBlocks>(new Map(initialScores.map((score, index) => [score, props.initialBooklet?.[index]?.blocks ?? []])))
const compositionChanged = ref(false)
const stale = new Set(initialScores.filter((_, index) => props.initialBooklet?.[index]?.active === false))
const isStale = computed(() => items.value.some(score => stale.has(score) && booklet.value.get(score)?.length))
const gap = ref('')
const editorialText = ref('')
let blockId = [...booklet.value.values()].reduce((max, blocks) => blocks.reduce((n, b) => Math.max(n, b.id), max), 0)
function targetGap() { return result.value.gaps.find(g => g.piece + ':' + g.before === gap.value) }
function addBlock(content: Omit<Extract<BookletBlock, {kind:'text'}>, 'before' | 'id'> | Omit<Extract<BookletBlock, {kind:'image'}>, 'before' | 'id'>) {
  const target = targetGap()
  if (!target) return false
  const score = items.value[target.piece]
  const next = new Map(booklet.value)
  next.set(score, [...(next.get(score) ?? []), { ...content, before: target.before, id: ++blockId }])
  booklet.value = next
  compositionChanged.value = true
  page.value = Math.min(target.page, Math.max(1, total.value))
  return true
}
function addText() {
  if (!editorialText.value.trim()) return
  if (addBlock({ kind: 'text', text: editorialText.value.trim() })) editorialText.value = ''
}
async function addImage(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  busy.value = true
  try { addBlock(await bookletImage(file)) }
  catch(e) { status.value = translate(e instanceof Error ? e.message : String(e)) }
  finally { input.value = ''; busy.value = false }
}
function updateBlock(score: Score, id: number, change?: {text: string} | {percentage: number}) {
  const next = new Map(booklet.value)
  const blocks = next.get(score) ?? []
  next.set(score, change ? blocks.map(b => b.id === id ? {...b, ...change} : b) : blocks.filter(b => b.id !== id))
  booklet.value = next
  compositionChanged.value = true
}
const busy = ref(false)
const status = ref('')
const result = computed(() => {
  try {
    if (isStale.value) throw new Error(translate('A música mudou desde a composição. Remova os blocos antigos e escolha novamente os intervalos.'))
    return { ...paginate(items.value, props.engraving, paper, breaks, booklet.value), error: '' }
  } catch (error) {
    return { pages: [], choices: [], gaps: [], error: error instanceof Error ? error.message : String(error) }
  }
})
const nabcWarning = computed(() => {
  const messages: string[] = []
  if (items.value.some((item) => (item.nabcLines ?? 0) > 2))
    messages.push('Apenas as duas primeiras camadas NABC são impressas.')
  const missing = new Set<string>()
  for (const page of result.value.pages)
    for (const part of page.fragments)
      for (const row of part.sheet.systems)
        for (const col of row.columns)
          for (const r of col.runs) for (const code of r.run.unsupported) missing.add(code)
  if (missing.size)
    messages.push(
      'NABC sem desenho, indicado por ? na impressão (' +
        [...missing].slice(0, 5).join(', ') +
        (missing.size > 5 ? '…' : '') +
        ').',
    )
  return messages.join(' ')
})
const total = computed(() => result.value.pages.length)
const pageLabel = computed(() =>
  total.value
    ? translate('Página {page} de {total}').replace('{page}', String(page.value)).replace('{total}', String(total.value))
    : translate('Sem páginas'),
)
watch(total, (n) => {
  page.value = Math.max(1, Math.min(page.value, n))
})
watch(page, () => stack.value?.scrollTo(0, 0))
watch(gap, () => { const target = targetGap(); if (target) page.value = target.page })
watch(format, (key) => {
  if (key === 'custom') return
  paper.width = key === 'A4' ? 210 : 148
  paper.height = key === 'A4' ? 297 : 210
})
watch([items, () => paper.width, () => paper.margin], () => {
  status.value = breaks.size
    ? 'Quebras manuais removidas porque a distribuição das pautas mudou.'
    : ''
  breaks.clear()
  selected.value = ''
  gap.value = ''
  page.value = 1
})
function move(i: number, delta: number) {
  const copy = [...items.value]
  const [piece] = copy.splice(i, 1)
  if (delta) copy.splice(i + delta, 0, piece)
  items.value = copy
}
function addBreak() {
  const key = selected.value
  breaks.add(key)
  page.value = result.value.choices.find((option) => option.key === key)?.page ?? 1
  selected.value = ''
}
async function perform(action: 'append' | 'pdf' | 'print') {
  if (busy.value) return
  status.value = ''
  busy.value = true
  try {
    if (action === 'append') {
      const files = await invoke<Attached[]>('print_files')
      for (const { page, source } of files) attached.set(page, source)
      if (files.length) items.value = [...items.value, ...files.map((file) => file.page)]
      return
    }
    if (!total.value) return
    await nextTick()
    if (action === 'print') {
      await document.fonts.ready
      window.print()
      return
    }
    const { vectorPdf, drawing } = await import('./vectorPdf')
    const { base64 } = await import('./export')
    const pages = Array.from(stack.value!.querySelectorAll('svg.paper'), drawing)
    const data = await base64(await vectorPdf(pages, paper.width, paper.height, props.engraving.musicFont))
    const pieces = items.value.map((item) => {
      const text = attached.get(item)
      return { title: item.title, text, index: text === undefined ? props.scores.indexOf(item) : undefined }
    })
    const file = await saveExport(props.name, 'pdf', data, pieces)
    if (file) status.value = translate('PDF salvo em {file}').replace('{file}', file)
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
  } finally {
    busy.value = false
  }
}
function keydown(e: KeyboardEvent) {
  if (e.key === 'Escape' && !busy.value) emit('close')
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'p') {
    e.preventDefault()
    void perform('print')
  }
}
onMounted(() => panel.value?.focus())
</script>
<template>
  <section v-dialog
    ref="panel"
    tabindex="-1"
    class="print-preview"
    role="dialog"
    :aria-label="translate('Prévia de impressão')"
    aria-modal="true"
    @keydown="keydown"
  >
    <component :is="'style'" v-if="total">{{
      '@page {size: ' + paper.width + 'mm ' + paper.height + 'mm; margin:0}'
    }}</component>
    <div class="print-toolbar sc-toolbar">
      <button class="sc-btn" :title="translate('Voltar ao editor (Esc)')" :disabled="busy" @click="emit('close')">
        <X />{{ translate('Voltar') }}
      </button>
      <strong>{{ translate('Impressão e PDF') }}</strong>
      <div class="pager">
        <button
          class="sc-btn sc-btn--icon"
          :aria-label="translate('Página anterior')"
          :title="translate('Página anterior')" :disabled="page <= 1" @click="page--">
          <ChevronLeft />
        </button>
        <span aria-live="polite">{{ pageLabel }}</span>
        <button
          class="sc-btn sc-btn--icon"
          :aria-label="translate('Próxima página')"
          :title="translate('Próxima página')" :disabled="page >= total" @click="page++">
          <ChevronRight />
        </button>
      </div>
      <button
        class="sc-btn sc-btn--elevated"
        :disabled="busy || !total"
        @click="perform('print')"
      >
        <Printer />{{ translate('Imprimir…') }}</button>
      <button class="sc-btn sc-btn--filled" :disabled="busy || !total" @click="perform('pdf')">
        <Download />{{ translate('Exportar PDF…') }}
      </button>
    </div>
    <fieldset :disabled="busy" class="print-options dense">
      <div role="status" v-if="status" class="message sc-note">{{ status }}</div>
      <div role="alert" class="message sc-note" v-if="nabcWarning">{{ nabcWarning }}</div>
      <details v-if="$slots.default">
        <summary>{{ translate('Estilo') }}</summary>
        <slot />
      </details>
      <h3>{{ translate('Papel') }}</h3>
      <div class="pair">
        <label
          >{{ translate('Formato') }}<select v-model="format">
            <option>A4</option>
            <option>A5</option>
            <option value="custom">{{ translate('Personalizado') }}</option>
          </select></label
        >
        <label
          >{{ translate('Margem (mm)') }}<input type="number" v-model.number="paper.margin" min="0" step="0.5"
        /></label>
      </div>
      <div class="pair" v-if="format === 'custom'">
        <label
          >{{ translate('Largura (mm)') }}<input type="number" min="80" max="500" v-model.number="paper.width"
        /></label>
        <label
          >{{ translate('Altura (mm)') }}<input type="number" min="80" max="500" v-model.number="paper.height"
        /></label>
      </div>
      <label
        >{{ translate('Cabeçalho') }}<input v-model="paper.header" :placeholder="translate('Opcional')" maxlength="180"
      /></label>
      <label>{{ translate('Rodapé') }}<input v-model="paper.footer" :placeholder="translate('Opcional')" maxlength="180" /></label>
      <label class="check"><input type="checkbox" v-model="paper.numbered" />{{ translate('Numerar páginas') }}</label>
      <label v-if="maestro?.some(m=>m.length)" class="check"><input type="checkbox" v-model="maestroOutput" />{{ translate('Incluir marcações na impressão e exportação') }}</label>
      <h3>{{ translate('Peças') }} · {{ items.length }}</h3>
      <p>{{ translate('A ordem e os anexos valem só para esta impressão.') }}</p>
      <div class="entry" v-for="(item, i) in items" :key="i">
        <span :title="item.title">{{ i + 1 }}. {{ item.title || translate('Sem título') }}</span>
        <button class="sc-btn sc-btn--icon" :aria-label="translate('Mover para cima')" :title="translate('Mover para cima')" :disabled="!i" @click="move(i, -1)"><ArrowUp /></button>
        <button
          class="sc-btn sc-btn--icon"
          :aria-label="translate('Mover para baixo')"
          :title="translate('Mover para baixo')" :disabled="i === items.length - 1" @click="move(i, 1)">
          <ArrowDown />
        </button>
        <button
          class="sc-btn sc-btn--icon"
          :aria-label="translate('Remover da impressão')"
          :title="translate('Remover da impressão')" @click="move(i, 0)"><X /></button>
      </div>
      <button class="wide" @click="perform('append')"><Plus />{{ glySupport ? translate('Adicionar GABC ou GLY…') : 'Adicionar GABC…' }}</button>
      <button v-if="scores.length > 1" class="wide" @click="items = [...scores]">
        {{ translate('Usar só a coleção aberta') }} ({{ scores.length }})
      </button>
      <label class="check" v-if="items.length > 1"
        ><input type="checkbox" v-model="paper.separate" />{{ translate('Cada peça em nova página') }}</label
      >
      <h3>{{ translate('Conteúdo entre pautas') }}</h3>
      <p>{{ translate('Os blocos valem só para esta impressão e mantêm a separação entre as pautas.') }}</p>
      <label>{{ translate('Antes da pauta') }}
        <select v-model="gap" data-booklet-gap>
          <option value="" disabled>{{ translate('Escolher pauta…') }}</option>
          <option v-for="g in result.gaps" :key="g.piece + ':' + g.before" :value="g.piece + ':' + g.before">
            {{ g.piece + 1 }} · {{ items[g.piece]?.title || translate('Sem título') }} · {{ translate('Pauta') }} {{ g.row }}
          </option>
        </select>
      </label>
      <label>{{ translate('Texto livre') }}
        <textarea class="sc-textarea" data-booklet-text v-model="editorialText" maxlength="20000" rows="3" :disabled="!gap" />
      </label>
      <button class="wide" data-booklet-add :disabled="!gap || !editorialText.trim()" @click="addText"><Plus />{{ translate('Adicionar texto') }}</button>
      <label>{{ translate('Adicionar imagem') }}
        <input type="file" accept="image/*" :disabled="!gap" @change="addImage" />
      </label>
      <template v-for="(item, index) in items" :key="'blocks-' + index">
        <div v-for="block in booklet.get(item)" :key="block.id" class="editorial-block">
          <div class="entry"><span>{{ item.title || translate('Sem título') }} · {{ block.kind === 'text' ? translate('Texto livre') : block.name }}</span>
            <button class="sc-btn sc-btn--icon" :title="translate('Remover bloco')" @click="updateBlock(item, block.id)"><X /></button>
          </div>
          <textarea v-if="block.kind === 'text'" class="sc-textarea" :value="block.text" maxlength="20000" rows="2"
            @change="updateBlock(item, block.id, { text: ($event.target as HTMLTextAreaElement).value })" />
          <label v-else>{{ translate('Largura da imagem (%)') }}
            <input type="number" min="10" max="100" :value="block.percentage" @change="updateBlock(item, block.id, { percentage: Math.round(Math.max(10, Math.min(100, Number(($event.target as HTMLInputElement).value) || 70))) })" />
          </label>
        </div>
      </template>
      <p v-if="compositionChanged">{{ translate('Para guardar os blocos no projeto, edite o conteúdo na partitura.') }}</p>
      <h3>{{ translate('Quebras de página') }}</h3>
      <label
        >{{ translate('Começar página antes de') }}
        <select v-model="selected">
          <option value="" disabled>{{ translate('Escolher pauta…') }}</option>
          <option
            v-for="choice in result.choices"
            :key="choice.key"
            :value="choice.key"
            :disabled="breaks.has(choice.key)"
          >
            {{ choice.label }} (p. {{ choice.page }})
          </option>
        </select>
      </label>
      <button class="wide" :disabled="!selected || !total" @click="addBreak">
        {{ translate('Adicionar quebra') }}
      </button>
      <template v-for="choice in result.choices" :key="choice.key">
        <button
          v-if="breaks.has(choice.key)"
          class="wide"
          :title="translate('Remover quebra')"
          @click="breaks.delete(choice.key)"
        >
          {{ choice.label }} <X />
        </button>
      </template>
    </fieldset>
    <div
      ref="stack"
      class="paper-stack sc-workspace"
      :style="{ '--paper-width': paper.width + 'mm', '--paper-height': paper.height + 'mm' }"
    >
      <p v-if="result.error" class="alert" role="alert">{{ result.error }}</p>
      <PrintPage
        v-for="(p, i) in result.pages"
        :key="i"
        :class="{ inactive: i + 1 !== page }"
        :page="p"
        :engraving="engraving"
        :marks="markMap"
      />
    </div>
  </section>
</template>
<style scoped>
.print-preview {
  position: fixed;
  inset: 0;
  z-index: 200;
  background: var(--parchment);
  display: grid;
  grid-template-columns: 295px 1fr;
  grid-template-rows: auto minmax(0, 1fr);
  outline: none;
}
.print-toolbar {
  grid-column: 1/-1;
}
.print-toolbar strong {
  font-weight: 600;
}
.pager,
.entry {
  display: flex;
  align-items: center;
}
.pager {
  gap: 6px;
  margin: auto;
  font-variant-numeric: tabular-nums;
}
.print-options {
  overflow: auto;
  min-width: 0;
  padding: 12px 16px 28px;
  margin: 0;
  border: none;
  background: var(--surface);
  border-right: 1px solid var(--rule);
}
h3 {
  font-size: 13px;
  font-weight: 600;
  color: var(--ink-soft);
  margin: 7px 0 11px;
}
h3:not(:first-child) {
  border-top: 1px solid var(--rule-soft);
  padding-top: 15px;
  margin-top: 18px;
}
label {
  display: block;
  color: var(--ink-soft);
  margin-bottom: 10px;
}
label.check {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 11px 0;
}
input:not([type='checkbox']),
select {
  display: block;
  width: 100%;
  height: 30px;
  margin-top: 5px;
}
.editorial-block { border-top: 1px solid var(--rule-soft); padding: 8px 0; }
.editorial-block textarea, .print-options textarea { width: 100%; resize: vertical; }
.wide {
  width: 100%;
  margin-top: 6px;
}
.pair {
  display: grid;
  gap: 10px;
  grid-template-columns: 1.2fr 1fr;
}
.pair label {
  min-width: 0;
}
p {
  color: var(--ink-muted);
}
.message {
  position: sticky;
  top: 0;
  margin-bottom: 8px;
  overflow-wrap: anywhere;
  z-index: 1;
}
.entry span {
  flex: 1;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-family: var(--font-serif);
}
.paper-stack {
  overflow: auto;
  padding: 24px;
  text-align: center;
}
.paper {
  max-width: 100%;
  width: var(--paper-width);
  height: auto;
  display: block;
  margin: auto;
  box-shadow: var(--elev-3);
}
.inactive {
  display: none;
}
</style>
<style>
@media print {
  #app > :not(.print-preview),
  .print-preview > :not(.paper-stack) {
    display: none !important;
  }
  html,
  body,
  #app,
  .print-preview,
  .paper-stack {
    display: block !important;
    position: static !important;
    overflow: visible !important;
    width: auto !important;
    height: auto !important;
    margin: 0 !important;
    padding: 0 !important;
    background: white !important;
    color-scheme: light;
    print-color-adjust: exact;
    -webkit-print-color-adjust: exact;
  }
  .paper-stack .paper {
    display: block !important;
    margin: 0 !important;
    box-shadow: none !important;
    width: var(--paper-width) !important;
    height: var(--paper-height) !important;
    max-width: none !important;
    break-inside: avoid;
  }
  .paper-stack .paper + .paper {
    break-before: page;
  }
}
</style>
