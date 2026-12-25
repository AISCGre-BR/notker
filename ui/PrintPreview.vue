<script setup lang="ts">
import { computed, nextTick, onMounted, reactive, ref, shallowRef, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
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
import { paginate, printDefaults } from './pagination'
import type { Score } from './model'
import type { Engraving } from './engraving'

const props = defineProps<{ scores: Score[]; piece: number; name: string; engraving: Engraving }>()
const emit = defineEmits<{ close: [] }>()
const panel = ref<HTMLElement>()
const stack = ref<HTMLElement>()
const items = shallowRef([props.scores[props.piece]])
const paper = reactive(printDefaults(props.engraving))
const format = ref('A4')
const page = ref(1)
const breaks = reactive(new Set<string>())
const selected = ref('')
const busy = ref(false)
const status = ref('')
const result = computed(() => {
  try {
    return { ...paginate(items.value, props.engraving, paper, breaks), error: '' }
  } catch (error) {
    return { pages: [], choices: [], error: error instanceof Error ? error.message : String(error) }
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
watch(total, (n) => {
  page.value = Math.max(1, Math.min(page.value, n))
})
watch(page, () => stack.value?.scrollTo(0, 0))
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
      const files = await invoke<Score[]>('print_files')
      if (files.length) items.value = [...items.value, ...files]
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
    const data = await base64(
      vectorPdf(pages, paper.width, paper.height, props.engraving.musicFont),
    )
    const file = await invoke<string | null>('export_score', {
      name: props.name,
      extension: 'pdf',
      data,
    })
    if (file) status.value = 'PDF salvo em ' + file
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
  <section
    ref="panel"
    tabindex="-1"
    class="print-preview"
    role="dialog"
    aria-label="Prévia de impressão"
    aria-modal="true"
    @keydown="keydown"
  >
    <component :is="'style'" v-if="total">{{
      '@page {size: ' + paper.width + 'mm ' + paper.height + 'mm; margin:0}'
    }}</component>
    <div class="print-toolbar">
      <button title="Voltar ao editor (Esc)" :disabled="busy" @click="emit('close')">
        <X />Voltar
      </button>
      <strong>Impressão</strong>
      <div class="pager">
        <button title="Página anterior" :disabled="page <= 1" @click="page--">
          <ChevronLeft />
        </button>
        <span aria-live="polite">{{
          total ? 'Página ' + page + ' de ' + total : 'Sem páginas'
        }}</span>
        <button title="Próxima página" :disabled="page >= total" @click="page++">
          <ChevronRight />
        </button>
      </div>
      <button :disabled="busy || !total" @click="perform('print')"><Printer />Imprimir…</button>
      <button class="primary" :disabled="busy || !total" @click="perform('pdf')">
        <Download />PDF vetorial…
      </button>
    </div>
    <fieldset :disabled="busy" class="print-options">
      <div role="status" v-if="status" class="message">{{ status }}</div>
      <div role="alert" class="message" v-if="nabcWarning">{{ nabcWarning }}</div>
      <h3>Papel</h3>
      <div class="pair">
        <label
          >Formato<select v-model="format">
            <option>A4</option>
            <option>A5</option>
            <option value="custom">Personalizado</option>
          </select></label
        >
        <label
          >Margem (mm)<input type="number" v-model.number="paper.margin" min="0" step="0.5"
        /></label>
      </div>
      <div class="pair" v-if="format === 'custom'">
        <label
          >Largura (mm)<input type="number" min="80" max="500" v-model.number="paper.width"
        /></label>
        <label
          >Altura (mm)<input type="number" min="80" max="500" v-model.number="paper.height"
        /></label>
      </div>
      <label
        >Cabeçalho<input v-model="paper.header" placeholder="Opcional" maxlength="180"
      /></label>
      <label>Rodapé<input v-model="paper.footer" placeholder="Opcional" maxlength="180" /></label>
      <label class="check"><input type="checkbox" v-model="paper.numbered" />Numerar páginas</label>
      <h3>Peças · {{ items.length }}</h3>
      <p>A ordem e os anexos valem só para esta impressão.</p>
      <div class="entry" v-for="(item, i) in items" :key="i">
        <span :title="item.title">{{ i + 1 }}. {{ item.title || 'Sem título' }}</span>
        <button title="Mover para cima" :disabled="!i" @click="move(i, -1)"><ArrowUp /></button>
        <button title="Mover para baixo" :disabled="i === items.length - 1" @click="move(i, 1)">
          <ArrowDown />
        </button>
        <button title="Remover da impressão" @click="move(i, 0)"><X /></button>
      </div>
      <button class="wide" @click="perform('append')"><Plus />Adicionar GABC ou GLY…</button>
      <button v-if="scores.length > 1" class="wide" @click="items = [...scores]">
        Usar só a coleção aberta ({{ scores.length }})
      </button>
      <label class="check" v-if="items.length > 1"
        ><input type="checkbox" v-model="paper.separate" />Cada peça em nova página</label
      >
      <h3>Quebras de página</h3>
      <label
        >Começar página antes de
        <select v-model="selected">
          <option value="" disabled>Escolher pauta…</option>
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
        Adicionar quebra
      </button>
      <template v-for="choice in result.choices" :key="choice.key">
        <button
          v-if="breaks.has(choice.key)"
          class="wide"
          title="Remover quebra"
          @click="breaks.delete(choice.key)"
        >
          {{ choice.label }} <X />
        </button>
      </template>
    </fieldset>
    <div
      ref="stack"
      class="paper-stack"
      :style="{ '--paper-width': paper.width + 'mm', '--paper-height': paper.height + 'mm' }"
    >
      <p v-if="result.error" role="alert">{{ result.error }}</p>
      <PrintPage
        v-for="(p, i) in result.pages"
        :key="i"
        :class="{ inactive: i + 1 !== page }"
        :page="p"
        :engraving="engraving"
      />
    </div>
  </section>
</template>
<style scoped>
.print-preview {
  position: fixed;
  inset: 0;
  z-index: 200;
  background: var(--panel);
  display: grid;
  grid-template-columns: 295px 1fr;
  grid-template-rows: 56px minmax(0, 1fr);
  outline: none;
}
.print-toolbar,
.pager,
.entry,
.check {
  display: flex;
  align-items: center;
  gap: 6px;
}
.print-toolbar {
  grid-column: 1/-1;
  padding: 0 14px;
  border-bottom: 1px solid var(--line);
}
.print-toolbar strong {
  margin-left: 12px;
  font-size: 15px;
}
.pager {
  margin: auto;
  font-variant-numeric: tabular-nums;
}
button {
  padding: 7px 10px;
}
.primary,
.primary:hover:not(:disabled) {
  background: var(--blue);
  color: #142034;
  font-weight: 600;
}
.primary:hover {
  filter: brightness(1.1);
}
.print-options {
  overflow: auto;
  min-width: 0;
  padding: 12px 17px 28px;
  margin: 0;
  border: none;
}
h3 {
  font-size: 14px;
  margin: 7px 0 11px;
}
h3:not(:first-child) {
  border-top: 1px solid #ffffff1f;
  padding-top: 15px;
  margin-top: 18px;
}
label {
  display: block;
  color: #dde0e6;
  margin-bottom: 10px;
}
label.check {
  display: flex;
  margin: 11px 0;
}
input:not([type='checkbox']),
select,
.wide {
  display: block;
  width: 100%;
  border: 1px solid #ffffff24;
  background: #222429;
  border-radius: 5px;
  padding: 7px 8px;
  margin-top: 5px;
  color: #fff;
}
.wide {
  display: flex;
  background: #ffffff09;
  color: var(--blue);
}
input[type='checkbox'] {
  accent-color: var(--blue);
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
  line-height: 1.45;
  color: #b7becb;
}
.message {
  position: sticky;
  top: 0;
  background: #1a2431;
  padding: 10px;
  color: var(--blue);
  overflow-wrap: anywhere;
  z-index: 1;
}
.entry {
  gap: 1px;
  padding: 1px 0;
}
.entry span {
  flex: 1;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.entry button {
  padding: 5px;
}
.paper-stack {
  overflow: auto;
  background: #191b1f;
  padding: 24px;
  text-align: center;
}
.paper {
  max-width: 100%;
  width: var(--paper-width);
  height: auto;
  display: block;
  margin: auto;
  box-shadow: 0 4px 17px #0006;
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
