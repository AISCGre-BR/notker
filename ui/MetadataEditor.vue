<script setup lang="ts">
import { computed, ref, onMounted } from 'vue'
import type { Score } from './model'
const props = defineProps<{ score: Score; busy: boolean; notice: string }>()
const dialog = ref<HTMLFormElement>()
onMounted(() => dialog.value?.focus())
const emit = defineEmits<{ close: []; save: [changes: { name: string; value: string }[]] }>()
const labels: Record<string, string> = {
  name: 'Título',
  'office-part': 'Parte litúrgica',
  mode: 'Modo',
  'mode-modifier': 'Modificador de modo',
  'mode-differentia': 'Differentia',
  annotation: 'Anotação',
  occasion: 'Ocasião',
  author: 'Autor',
  book: 'Livro',
  manuscript: 'Manuscrito',
  'manuscript-reference': 'Referência do manuscrito',
  transcriber: 'Transcritor',
  language: 'Idioma',
  commentary: 'Comentário',
  'score-copyright': 'Direitos da partitura',
  'gabc-copyright': 'Direitos do GABC',
}
const original = Object.fromEntries(props.score.headers ?? [])
const fields = ref(
  Object.entries({
    ...Object.fromEntries(Object.keys(labels).map((k) => [k, ''])),
    ...original,
  }).map(([name, value]) => ({ name, value })),
)
const custom = ref('')
const error = ref('')
const structural = (name: string) => ['staff-lines', 'nabc-lines'].includes(name)
const changes = computed(() => fields.value.filter((f) => f.value !== (original[f.name] ?? '')))
function add() {
  const name = custom.value.trim()
  if (
    !/^[a-zA-Z0-9_]+(?:-[a-zA-Z0-9_]+)*$/.test(name) ||
    fields.value.some((f) => f.name === name)
  ) {
    error.value = 'Informe um nome de campo novo e válido.'
    return
  }
  fields.value.push({ name, value: '' })
  custom.value = ''
  error.value = ''
}
function save() {
  if (changes.value.some((f) => f.value.trim() !== f.value || /[;\r\n%]/.test(f.value))) {
    error.value =
      'Campos alterados devem estar em uma linha, sem ; ou % e sem espaços nas extremidades.'
    return
  }
  emit('save', changes.value)
}
</script>
<template>
  <div class="advanced-back" @click.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form
      ref="dialog"
      tabindex="-1"
      class="advanced-dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Metadados GABC"
      @submit.prevent="save"
    >
      <header>
        <strong>Metadados da peça</strong
        ><button type="button" @click="emit('close')" aria-label="Fechar">×</button>
      </header>
      <div class="advanced-body">
        <label v-for="field in fields" :key="field.name">
          <span
            >{{ labels[field.name] ?? field.name }} <small>{{ field.name }}</small></span
          >
          <textarea v-if="field.value.includes('\n')" v-model="field.value" readonly rows="2" />
          <input v-else v-model="field.value" :readonly="structural(field.name)" :disabled="busy" />
        </label>
        <div class="advanced-row">
          <input
            v-model="custom"
            placeholder="Nome de outro campo GABC"
            aria-label="Nome do campo"
            @keydown.enter.prevent="add"
          /><button type="button" @click="add">Adicionar</button>
        </div>
        <small
          >Campos repetidos: altera-se apenas a última ocorrência. Edite campos estruturais e
          multilinha em Código.</small
        >
      </div>
      <p v-if="error || notice" role="alert">{{ error || notice }}</p>
      <footer>
        <button type="button" @click="emit('close')">Cancelar</button
        ><button :disabled="busy || !changes.length" type="submit">Aplicar</button>
      </footer>
    </form>
  </div>
</template>
