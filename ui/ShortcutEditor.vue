<script setup lang="ts">
import { ref } from 'vue'
import {
  shortcutDefaults,
  shortcutLabels,
  shortcutChord,
  shortcutError,
  type ShortcutAction,
  type Shortcuts,
} from './shortcuts'
const shortcuts = defineModel<Shortcuts>({ required: true })
const error = ref('')
function reset() {
  shortcuts.value = { ...shortcutDefaults }
  error.value = ''
}
function capture(action: ShortcutAction, event: KeyboardEvent) {
  if (event.key === 'Tab' || event.key === 'Escape') return
  event.preventDefault()
  event.stopPropagation()
  const chord = shortcutChord(event)
  if (!chord) return
  error.value = shortcutError(shortcuts.value, action, chord)
  if (!error.value) shortcuts.value = { ...shortcuts.value, [action]: chord }
}
</script>
<template>
  <small
    >Selecione um campo e pressione a nova combinação. Atalhos de seleção, edição de código e
    histórico permanecem reservados.</small
  >
  <p v-if="error" class="alert" role="alert">{{ error }}</p>
  <div class="shortcuts">
    <label v-for="(label, id) in shortcutLabels" :key="id" class="sc-field"
      ><span>{{ label }}</span
      ><input class="sc-input" :value="shortcuts[id]" readonly @keydown="capture(id, $event)"
    /></label>
  </div>
  <button class="sc-btn sc-btn--elevated reset" type="button" @click="reset">
    Restaurar atalhos padrão
  </button>
</template>
<style scoped>
.shortcuts {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 12px;
}
.reset {
  justify-self: start;
}
</style>
