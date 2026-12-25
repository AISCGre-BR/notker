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
  <div class="advanced-back" @click.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form
      ref="dialog"
      tabindex="-1"
      class="advanced-dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Atalhos"
      @submit.prevent="emit('save', draft)"
    >
      <header>
        <strong>Atalhos de teclado</strong
        ><button type="button" aria-label="Fechar" @click="emit('close')">×</button>
      </header>
      <div class="advanced-body">
        <small
          >Selecione um campo e pressione a nova combinação. Atalhos de seleção, edição de código e
          histórico permanecem reservados.</small
        >
        <label v-for="(label, id) in shortcutLabels" :key="id"
          >{{ label }}<input :value="draft[id]" readonly @keydown="capture(id, $event)"
        /></label>
      </div>
      <p v-if="error" role="alert">{{ error }}</p>
      <footer>
        <button
          type="button"
          @click="resetShortcuts"
        >
          Restaurar padrões</button
        ><button type="button" @click="emit('close')">Cancelar</button
        ><button type="submit">Aplicar</button>
      </footer>
    </form>
  </div>
</template>
