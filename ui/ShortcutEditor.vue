<script setup lang="ts">
import { ref, onMounted } from 'vue'
import {
  shortcutDefaults,
  shortcutLabels,
  shortcutChord,
  shortcutError,
  type ShortcutAction,
  type Shortcuts,
} from './shortcuts'
const props = defineProps<{ shortcuts: Shortcuts }>()
const dialog = ref<HTMLFormElement>()
onMounted(() => dialog.value?.focus())
const emit = defineEmits<{ close: []; save: [shortcuts: Shortcuts] }>()
const draft = ref({ ...props.shortcuts })
const error = ref('')
function resetShortcuts() {
  draft.value = {...shortcutDefaults}
  error.value = ''
}
function capture(action: ShortcutAction, event: KeyboardEvent) {
  if (event.key === 'Tab' || event.key === 'Escape') return
  event.preventDefault()
  event.stopPropagation()
  const chord = shortcutChord(event)
  if (!chord) return
  error.value = shortcutError(draft.value, action, chord)
  if (!error.value) draft.value[action] = chord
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
      aria-label="Atalhos"
      @submit.prevent="emit('save', draft)"
    >
      <h2 class="sc-dialog__title">Atalhos de teclado</h2>
      <div class="dialog-body">
        <small
          >Selecione um campo e pressione a nova combinação. Atalhos de seleção, edição de código e
          histórico permanecem reservados.</small
        >
        <label v-for="(label, id) in shortcutLabels" :key="id" class="sc-field"
          ><span>{{ label }}</span
          ><input class="sc-input" :value="draft[id]" readonly @keydown="capture(id, $event)"
        /></label>
      </div>
      <p v-if="error" class="alert" role="alert">{{ error }}</p>
      <div class="sc-dialog__actions">
        <button
          class="sc-btn"
          type="button"
          @click="resetShortcuts"
        >
          Restaurar padrões</button
        ><span class="sc-spacer" /><button
          class="sc-btn sc-btn--elevated"
          type="button"
          @click="emit('close')"
        >
          Cancelar</button
        ><button class="sc-btn sc-btn--filled" type="submit">Aplicar</button>
      </div>
    </form>
  </div>
</template>
