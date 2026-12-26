<script setup lang="ts">
// A tradução em um campo só, em sílabas. A pauta logo abaixo mostra onde cada uma cai.
import { computed, onMounted, ref } from 'vue'
import type { Group } from './model'
import { placeSyllables, slots } from './translation'
const props = defineProps<{ groups: Group[]; changed: boolean; busy: boolean; notice: string }>()
const text = defineModel<string>({ required: true })
const emit = defineEmits<{ close: []; save: []; caret: [group: number] }>()
const field = ref<HTMLTextAreaElement>()
const list = computed(() => slots(props.groups))
const result = computed(() => placeSyllables(text.value, list.value))
const invalid = computed(() => /[()[\]{}\\<>%$]/.exec(text.value)?.[0])
const left = computed(() => list.value.length - result.value.placed.length)
defineExpose({ focusGroup })

/** Põe o cursor na tradução de uma sílaba. */
function focusGroup(group?: number) {
  const at = result.value.placed.find((p) => p.group === group)
  field.value?.focus()
  if (at) field.value?.setSelectionRange(at.start, at.end)
  else field.value?.setSelectionRange(text.value.length, text.value.length)
}
function follow() {
  const at = field.value?.selectionStart ?? 0
  const { placed } = result.value
  const under = placed.filter((p) => p.start <= at).at(-1)
  if (under) emit('caret', under.group)
}
function save() {
  if (!invalid.value && props.changed && !props.busy) emit('save')
}
function key(event: KeyboardEvent) {
  if (event.isComposing) return
  if (event.key === 'Escape') emit('close')
  else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) save()
  else return
  event.preventDefault()
}
onMounted(() => focusGroup())
</script>

<template>
  <form class="translation-strip" aria-label="Tradução" @submit.prevent="save" @keydown.stop="key">
    <strong>Tradução</strong>
    <textarea
      ref="field"
      v-model="text"
      class="sc-textarea sc-serif"
      rows="3"
      aria-label="Tradução em sílabas"
      placeholder="Se-nhor, ten-de pi-e-da-de de nós"
      spellcheck="false"
      :disabled="busy"
      @keyup="follow"
      @click="follow"
      @input="follow"
    />
    <span class="buttons">
      <button
        class="sc-btn sc-btn--filled"
        title="Aplicar (Ctrl+Enter)"
        :disabled="busy || !!invalid || !changed"
      >
        Aplicar tradução
      </button>
      <button type="button" class="sc-btn" title="Cancelar (Esc)" @click="emit('close')">
        Cancelar
      </button>
    </span>
    <span v-if="invalid" class="alert" role="alert"
      >Retire o sinal {{ invalid }}. O GABC o usa com outro sentido.</span
    >
    <span v-else-if="notice" class="alert" role="alert">{{ notice }}</span>
    <span v-else-if="result.excess" class="alert" role="status"
      >{{ result.excess }} sílaba(s) não couberam: a letra tem {{ list.length }}.</span
    >
    <span v-else class="guidance" role="status"
      >Hífen separa sílabas · _ pula uma nota · ~ junta duas palavras na mesma nota · linha nova
      começa a próxima frase<template v-if="text && left">
        · {{ left }} ainda sem tradução</template
      ></span
    >
  </form>
</template>

<style scoped>
.translation-strip {
  display: grid;
  flex: 1;
  grid-template-columns: auto minmax(0, 1fr) auto;
  gap: 4px 12px;
  align-items: start;
}
.sc-textarea {
  min-height: 0;
  padding: 6px 10px;
  font-size: 16px;
  line-height: 22px;
  resize: vertical;
}
.buttons {
  display: grid;
  gap: 4px;
}
.translation-strip > :last-child {
  grid-column: 2;
  font-size: 12px;
}
</style>
