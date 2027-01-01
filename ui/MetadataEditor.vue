<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, onMounted, ref, watch } from 'vue'
import { untitled, type Score } from './model'
import { headingFields, modeField, officeParts, type HeaderChange } from './headings'
import { styleHeader } from './presets'
import type { Engraving } from './engraving'
import { textFamily } from './layout'
import TextStyles from './TextStyles.vue'
import { textStyles, type TextRole } from './textStyles'
const props = defineProps<{
  score: Score
  engraving: Engraving
  /** O estilo está guardado na partitura. */
  own: boolean
  /** Aberto a partir da pauta, para dar ou corrigir o título. */
  title?: boolean
  busy: boolean
  notice: string
}>()
const emit = defineEmits<{
  close: []
  save: [changes: HeaderChange[], style: Engraving]
}>()
const main = {
  ...headingFields,
  ...modeField,
} as const
const labels: Record<string, string> = {
  'mode-modifier': 'Modificador de modo',
  'mode-differentia': 'Differentia',
  annotation: 'Anotação',
  author: 'Autor',
  book: 'Livro',
  manuscript: 'Manuscrito',
  'manuscript-reference': 'Referência do manuscrito',
  transcriber: 'Transcritor',
  language: 'Idioma',
  'score-copyright': 'Direitos da partitura',
  'gabc-copyright': 'Direitos do GABC',
}
const original = Object.fromEntries(props.score.headers ?? [])
// O nome provisório de uma peça nova não precisa ser apagado antes de escrever.
const initial = (name: string, value: string) => (name === 'name' && value === untitled ? '' : value)
const fields = ref(
  Object.entries({
    ...Object.fromEntries([...Object.keys(main), ...Object.keys(labels)].map((k) => [k, ''])),
    ...original,
  })
    .filter(([name]) => name !== styleHeader)
    .map(([name, value]) => ({ name, value: initial(name, value), initial: initial(name, value) })),
)
const field = (name: string) => fields.value.find((f) => f.name === name)!
const others = computed(() => fields.value.filter((f) => !(f.name in main)))
const filled = computed(() => others.value.filter((f) => f.value).length)
// Os ajustes só chegam à partitura com Aplicar.
const style = ref<Engraving>({ ...props.engraving, title: props.engraving.title || !!props.title })
const restyled = computed(() =>
  (Object.keys(style.value) as (keyof Engraving)[]).some((key) => style.value[key] !== props.engraving[key]),
)
const roles = ['title', 'subtitle', 'commentary', 'mode'] as const
// A prévia guarda as proporções da folha.
const look = (role: TextRole, size: number) => {
  const keys = textStyles[role]
  return {
    fontFamily: textFamily(style.value[keys.font]),
    fontSize: (size * style.value[keys.size]) / 100 + 'px',
    color: style.value[keys.color],
  }
}
const custom = ref('')
const openingStyle = JSON.stringify(style.value)
/** Um clique fora só fecha a janela se nada foi mudado nela. */
function leave() {
  if (changes.value.length || custom.value || JSON.stringify(style.value) !== openingStyle)
    error.value = translate('Há mudanças não aplicadas. Use Aplicar ou Cancelar.')
  else emit('close')
}
const error = ref('')
const structural = (name: string) => ['staff-lines', 'nabc-lines'].includes(name)
const changes = computed(() => fields.value.filter((f) => f.value !== f.initial))
const subtitle = computed(() =>
  [field('office-part').value, field('occasion').value].filter(Boolean).join(' · '),
)
// Escrever um título ou subtítulo já o mostra, como no painel. A escolha feita na caixa prevalece.
const chosen = ref(false)
for (const name of Object.keys(headingFields))
  watch(
    () => field(name).value,
    (value) => {
      if (value.trim() && !chosen.value) style.value.title = true
    },
  )
let first: HTMLInputElement | null = null
const setFirst = (el: unknown) => (first = el as HTMLInputElement | null)
onMounted(() => first?.focus())
function add() {
  const name = custom.value.trim()
  if (
    !/^[a-zA-Z0-9_]+(?:-[a-zA-Z0-9_]+)*$/.test(name) ||
    name === styleHeader ||
    fields.value.some((f) => f.name === name)
  ) {
    error.value = translate('Informe um nome de campo novo e válido.')
    return
  }
  fields.value.push({ name, value: '', initial: '' })
  custom.value = ''
  error.value = ''
}
function save() {
  for (const f of changes.value) f.value = f.value.trim()
  if (changes.value.some((f) => /[;\r\n%]/.test(f.value))) {
    error.value = translate('Escreva cada campo em uma linha, sem os sinais ; e %.')
    return
  }
  emit(
    'save',
    // Um campo vazio sai do arquivo. A peça sempre tem um nome.
    changes.value.map(({ name, value }) => ({
      name,
      value: value || (name === 'name' ? untitled : null),
    })),
    { ...style.value },
  )
}
</script>
<template>
  <div class="overlay sc-backdrop" @pointerdown.self="leave" @keydown.esc.stop="emit('close')">
    <form v-dialog
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      :aria-label="translate('Metadados GABC')"
      novalidate
      @submit.prevent="save"
    >
      <h2 class="sc-dialog__title">{{ translate('Título e dados da peça') }}</h2>
      <div class="dialog-body">
        <div class="preview" aria-hidden="true" :class="{ off: !style.title }">
          <span class="preview-mode" :style="look('mode', 13)">{{ field('mode').value }}</span>
          <strong :style="look('title', 21)">{{ field('name').value || 'Título' }}</strong>
          <span :style="look('subtitle', 12.6)">{{ subtitle }}</span>
          <em :style="look('commentary', 10.5)">{{ field('commentary').value }}</em>
        </div>
        <label class="check">
          <input v-model="style.title" type="checkbox" @change="chosen = true" /> {{ translate('Mostrar título, ocasião e referência na partitura') }}
        </label>
        <div class="main">
          <label v-for="([label, example], name) in main" :key="name" class="sc-field" :class="{ wide: name === 'name' }">
            <span>{{ label }}</span>
            <input
              :ref="name === 'name' ? setFirst : undefined"
              v-model="field(name).value"
              class="sc-input sc-serif"
              :placeholder="example"
              :list="name === 'office-part' ? 'office-parts' : undefined"
              :disabled="busy"
            />
          </label>
          <datalist id="office-parts">
            <option v-for="part in officeParts" :key="part" :value="part" />
          </datalist>
        </div>
        <fieldset class="looks">
          <legend>{{ translate('Fonte, tamanho e cor') }}</legend>
          <TextStyles v-model="style" :roles="roles" :lines="score.lines" wide />
          <small>{{
            own ? translate('Valem só para esta partitura.') : translate('Valem para todas as partituras, como no painel Aparência.')
          }}</small>
        </fieldset>
        <details>
          <summary>{{ translate('Outros dados') }}<small v-if="filled"> · {{ filled }} {{ translate('preenchido(s)') }}</small></summary>
          <div class="main">
            <label v-for="item in others" :key="item.name" class="sc-field">
              <span>{{ labels[item.name] ?? item.name }} <small>{{ item.name }}</small></span>
              <textarea
                v-if="item.value.includes('\n')"
                v-model="item.value"
                class="sc-textarea"
                readonly
                rows="2"
              />
              <input
                v-else
                v-model="item.value"
                class="sc-input"
                :readonly="structural(item.name)"
                :disabled="busy"
              />
            </label>
          </div>
          <div class="add">
            <input
              v-model="custom"
              class="sc-input"
              :placeholder="translate('Nome de outro campo GABC')"
              :aria-label="translate('Nome do campo')"
              @keydown.enter.prevent="add"
            /><button class="sc-btn sc-btn--elevated" type="button" @click="add">{{ translate('Adicionar') }}</button>
          </div>
          <small
            >{{ translate('Se um campo se repete, só a última ocorrência muda. Os que têm várias linhas e os estruturais são editados em Código.') }}</small
          >
        </details>
      </div>
      <p v-if="error || notice" class="alert" role="alert">{{ error || notice }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn sc-btn--elevated" type="button" @click="emit('close')">{{ translate('Cancelar') }}</button>
        <button
          class="sc-btn sc-btn--filled"
          :disabled="busy || (!changes.length && !restyled)"
          type="submit"
        >
          {{ translate('Aplicar') }}
        </button>
      </div>
    </form>
  </div>
</template>

<style scoped>
.preview {
  position: relative;
  display: grid;
  justify-items: center;
  min-height: 92px;
  padding: 12px 16px;
  border-radius: var(--radius-md);
  background: white;
  box-shadow: 0 0 0 1px var(--rule-soft);
  color: black;
  font-family: 'Latin Modern Roman', var(--font-serif);
  line-height: 1.35;
  overflow-wrap: anywhere;
  text-align: center;
}
.preview.off > :not(.preview-mode) {
  opacity: 0.3;
}
.preview strong {
  font-weight: 400;
}
.preview em {
  justify-self: end;
}
.preview-mode {
  position: absolute;
  bottom: 12px;
  left: 16px;
}
.looks {
  min-width: 0;
  margin: 0;
  padding: 0;
  border: 0;
}
.looks legend {
  padding: 0 0 4px;
  font-size: 13px;
  font-weight: 600;
}
.main {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px 14px;
}
.wide {
  grid-column: 1 / -1;
}
.wide .sc-input {
  font-size: 18px;
}
summary {
  cursor: pointer;
  padding: 6px 0;
  font-size: 13px;
  font-weight: 600;
}
.add {
  display: flex;
  gap: 8px;
  margin: 12px 0 6px;
}
.add .sc-input {
  flex: 1;
  height: 30px;
}
</style>
