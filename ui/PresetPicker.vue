<script setup lang="ts">
import { t as translate } from './i18n'
// Escolher, criar e atualizar um estilo com nome.
import { computed, nextTick, ref } from 'vue'
import type { Engraving } from './engraving'
import { builtins, nameError, sameStyle, type Preset } from './presets'
const props = defineProps<{ style: Engraving; presets: Preset[]; label: string }>()
const emit = defineEmits<{ choose: [preset: Preset]; save: [name: string] }>()
const all = computed(() => [...builtins, ...props.presets])
// Depois de um ajuste, o estilo de partida ainda pode ser atualizado.
const last = ref<string>()
const active = computed(() => {
  const same = all.value.filter((preset) => sameStyle(props.style, preset))
  return same.find((preset) => preset.name === last.value) ?? same[0]
})
last.value = active.value?.name
const base = computed(() => props.presets.find((p) => p.name === last.value))
const creating = ref(false)
const name = ref('')
const field = ref<HTMLInputElement>()
const error = ref('')
function pick(event: Event) {
  const chosen = all.value.find((p) => p.name === (event.target as HTMLSelectElement).value)
  if (!chosen) return
  last.value = chosen.name
  emit('choose', chosen)
}
async function start() {
  creating.value = true
  name.value = error.value = ''
  await nextTick()
  field.value?.focus()
}
function create() {
  error.value = nameError(props.presets, name.value)
  if (error.value) return
  last.value = name.value.trim()
  emit('save', name.value)
  creating.value = false
}
</script>

<template>
  <div class="presets">
    <select :value="active?.name ?? ''" :aria-label="label" @change="pick">
      <option v-if="!active" value="" disabled>
        {{ base ? base.name + ' (alterado)' : 'Personalizado' }}
      </option>
      <optgroup :label="translate('Do Notker')">
        <option v-for="p in builtins" :key="p.name" :value="p.name">{{ p.name }}</option>
      </optgroup>
      <optgroup v-if="presets.length" :label="translate('Meus estilos')">
        <option v-for="p in presets" :key="p.name" :value="p.name">{{ p.name }}</option>
      </optgroup>
    </select>
    <form v-if="creating" @submit.prevent="create" @keydown.esc.stop="creating = false">
      <input ref="field" v-model="name" :placeholder="translate('Nome do estilo')" :aria-label="translate('Nome do novo estilo')" />
      <button type="submit" class="sc-btn sc-btn--filled">{{ translate('Criar') }}</button>
      <button type="button" class="sc-btn" @click="creating = false">{{ translate('Cancelar') }}</button>
    </form>
    <div v-else class="actions">
      <button type="button" class="sc-btn sc-btn--elevated" @click="start">{{ translate('Salvar como novo…') }}</button>
      <button
        v-if="base && !active"
        type="button"
        class="sc-btn"
        :title="translate('Gravar os ajustes atuais em “') + base.name + '”'"
        @click="emit('save', base.name)"
      >
        {{ translate('Atualizar “') }}{{ base.name }}”
      </button>
    </div>
    <p v-if="error" class="alert" role="alert">{{ error }}</p>
  </div>
</template>

<style scoped>
.presets {
  display: grid;
  gap: 6px;
}
.presets > select {
  width: 100%;
}
form,
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
form input {
  flex: 1 1 120px;
}
</style>
