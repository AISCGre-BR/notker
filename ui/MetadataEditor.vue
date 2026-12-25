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
  <div class="overlay sc-backdrop" @click.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form
      ref="dialog"
      tabindex="-1"
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Metadados GABC"
      @submit.prevent="save"
    >
      <h2 class="sc-dialog__title">Metadados da peça</h2>
      <div class="dialog-body">
        <label v-for="field in fields" :key="field.name" class="sc-field">
          <span
            >{{ labels[field.name] ?? field.name }} <small>{{ field.name }}</small></span
          >
          <textarea class="sc-textarea" v-if="field.value.includes('\n')" v-model="field.value" readonly rows="2" />
          <input v-else class="sc-input" v-model="field.value" :readonly="structural(field.name)" :disabled="busy" />
        </label>
        <div class="add">
          <input
            v-model="custom"
            class="sc-input"
            placeholder="Nome de outro campo GABC"
            aria-label="Nome do campo"
            @keydown.enter.prevent="add"
          /><button class="sc-btn sc-btn--elevated" type="button" @click="add">Adicionar</button>
        </div>
        <small
          >Campos repetidos: altera-se apenas a última ocorrência. Edite campos estruturais e
          multilinha em Código.</small
        >
      </div>
      <p v-if="error || notice" class="alert" role="alert">{{ error || notice }}</p>
      <div class="sc-dialog__actions">
        <button
          class="sc-btn sc-btn--elevated"
          type="button"
          @click="emit('close')"
        >
          Cancelar</button
        ><button
          class="sc-btn sc-btn--filled"
          :disabled="busy || !changes.length"
          type="submit"
        >Aplicar</button>
      </div>
    </form>
  </div>
</template>

<style scoped>
.add {
  display: flex;
  gap: 8px;
}
.add .sc-input {
  flex: 1;
  height: 30px;
}
</style>
