<script setup lang="ts">
import { t } from './i18n'
// Um texto em sílabas, para a letra e para a tradução. A pauta ao lado mostra onde cada uma cai.
import { computed, ref } from 'vue'
import { placeSyllables, type Slot } from './translation'
const props = defineProps<{
  name: string
  placeholder: string
  slots: Slot[]
  /** O sinal que não pode ser gravado. */
  invalid?: string
  /** O que dizer quando sobram sílabas e quando faltam. */
  excessNote: string
  leftNote: string
  disabled: boolean
  /** Executa um atalho de arquivo, como Ctrl+S, ou não devolve nada. */
  shortcut: (event: KeyboardEvent) => Promise<unknown> | undefined
}>()
const text = defineModel<string>({ required: true })
const emit = defineEmits<{ save: []; caret: [group: number] }>()
const field = ref<HTMLTextAreaElement>()
const result = computed(() => placeSyllables(text.value, props.slots))
const left = computed(() => props.slots.length - result.value.placed.length)
defineExpose({ focusGroup })

/** Põe o cursor no texto de uma sílaba. */
function focusGroup(group?: number) {
  const at = result.value.placed.find((p) => p.group === group)
  field.value?.focus()
  if (at) field.value?.setSelectionRange(at.start, at.end)
  else field.value?.setSelectionRange(text.value.length, text.value.length)
}
function follow() {
  const at = field.value?.selectionStart ?? 0
  const under = result.value.placed.filter((p) => p.start <= at).at(-1)
  if (under) emit('caret', under.group)
}
function key(event: KeyboardEvent) {
  if (event.isComposing) return
  if (event.key === 'Escape') field.value?.blur()
  else if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) emit('save')
  else if (!props.shortcut(event)) return
  event.preventDefault()
}
</script>

<template>
  <div class="syllable-field" @keydown.stop="key">
    <textarea
      ref="field"
      v-model="text"
      class="sc-textarea sc-serif"
      rows="6"
      :aria-label="name"
      :placeholder="placeholder"
      spellcheck="false"
      :disabled="disabled"
      @keyup="follow"
      @click="follow"
      @input="follow"
      @blur="emit('save')"
    />
    <span v-if="invalid" class="alert" role="alert"
      >{{ t('Retire o sinal') }} {{ invalid }}{{ t('. O GABC o usa com outro sentido.') }}</span
    >
    <span v-else-if="result.excess" class="alert" role="status"
      >{{ result.excess }} {{ t('sílaba(s) não couberam:') }} {{ excessNote }} {{ slots.length }}.</span
    >
    <span v-else class="guidance" role="status"
      >{{ t('Hífen separa sílabas · _ pula uma nota · ~ junta duas palavras na mesma nota · linha nova começa a próxima frase') }}<template v-if="text && left"> · {{ left }} {{ leftNote }}</template></span
    >
  </div>
</template>

<style scoped>
.syllable-field {
  display: grid;
}
.sc-textarea {
  min-height: 0;
  padding: 6px 10px;
  font-size: 16px;
  line-height: 22px;
  resize: vertical;
}
.syllable-field > :last-child {
  margin: 6px 0 0;
  font-size: 12px;
  line-height: 16px;
}
</style>
