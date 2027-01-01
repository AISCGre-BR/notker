<script setup lang="ts">
import { t } from './i18n'
// Título e subtítulo no próprio painel. Cada campo é gravado ao sair dele ou com Enter.
import { computed, ref } from 'vue'
import { headingFields, modeField, officeParts, type HeaderChange } from './headings'
import { untitled, type Score } from './model'
const props = defineProps<{ score: Score; disabled: boolean; withMode?: boolean }>()
const emit = defineEmits<{ change: [changes: HeaderChange[]]; more: [] }>()
const shown = props.withMode ? { ...headingFields, ...modeField } : headingFields
const error = ref('')
const values = computed(() => {
  const headers = Object.fromEntries(props.score.headers ?? [])
  return headers.name === untitled ? { ...headers, name: '' } : headers
})
function set(name: string, event: Event) {
  const field = event.target as HTMLInputElement
  const value = field.value.trim()
  if (value === (values.value[name] ?? '')) return
  error.value = /[;%]/.test(value) ? 'Retire os sinais ; e %. O GABC os usa com outro sentido.' : ''
  if (!error.value) emit('change', [{ name, value: value || (name === 'name' ? untitled : null) }])
}
</script>

<template>
  <div class="heading-fields">
    <label v-for="([label, example], name) in shown" :key="name">
      <span>{{ label }}</span>
      <input
        type="text"
        :value="values[name] ?? ''"
        :placeholder="example"
        :list="name === 'office-part' ? 'panel-office-parts' : undefined"
        :disabled="disabled"
        @change="set(name, $event)"
        @keydown.enter="($event.target as HTMLInputElement).blur()"
      />
    </label>
    <datalist id="panel-office-parts">
      <option v-for="part in officeParts" :key="part" :value="part" />
    </datalist>
    <p v-if="error" class="alert" role="alert">{{ error }}</p>
    <button class="sc-btn" type="button" :disabled="disabled" @click="emit('more')">
      {{ t('Todos os dados da peça…') }}
    </button>
  </div>
</template>

<style scoped>
.heading-fields {
  display: grid;
  gap: 6px;
  padding: 4px 0 8px;
}
label {
  display: grid;
  gap: 2px;
  font-size: 12px;
}
input {
  width: 100%;
}
.sc-btn {
  justify-self: start;
}
</style>
