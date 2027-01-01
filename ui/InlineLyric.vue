<script setup lang="ts">
import { t as translate } from './i18n'
import { Check, X } from '@lucide/vue'
import LyricToolbar from './LyricToolbar.vue'
import { ref, onMounted } from 'vue'
const props = defineProps<{ lyric: string; x: number; y: number; busy: boolean }>()
const emit = defineEmits<{
  close: []
  save: [text: string, next?: boolean]
  navigate: [direction: number, text: string]
}>()
const input = ref<HTMLInputElement>()
const text = ref(props.lyric)
const field = () => input.value
const windowWidth = () => window.innerWidth
const windowHeight = () => window.innerHeight
onMounted(() => {
  input.value?.focus()
  input.value?.select()
})
/** Um clique fora guarda o que foi escrito. */
function leave() {
  if (props.busy) return
  if (text.value === props.lyric) emit('close')
  else emit('save', text.value)
}
defineExpose({ leave })
function key(e: KeyboardEvent) {
  if (e.isComposing || (e.target !== input.value && e.key !== 'Escape')) return
  if (e.key === 'Escape') emit('close')
  else if (e.key === 'Enter') emit('save', text.value)
  else if (!e.ctrlKey && (e.key === '-' || e.key === ' ')) emit('save', text.value, e.key === '-')
  else if (e.ctrlKey && ['ArrowLeft', 'ArrowRight'].includes(e.key))
    emit('navigate', e.key === 'ArrowLeft' ? -1 : 1, text.value)
  else return
  e.preventDefault()
}
</script>
<template>
  <form
    class="inline-lyric sc-menu"
    :style="{
      left: Math.max(6, Math.min(x - 85, windowWidth() - 236)) + 'px',
      top: Math.max(6, Math.min(y - 18, windowHeight() - 146)) + 'px',
    }"
    @keydown.stop="key"
    @submit.prevent="emit('save', text)"
    @pointerdown.stop
  >
    <LyricToolbar v-model="text" :field="field" :disabled="busy" />
    <input
      ref="input"
      class="sc-input"
      :aria-label="translate('Sílaba na pauta')"
      v-model="text"
      :disabled="busy"
      autocomplete="off"
    />
    <button
      class="sc-btn sc-btn--icon sc-btn--tonal"
      :aria-label="translate('Aplicar')"
      :title="translate('Aplicar (Enter)')"
      :disabled="busy"
    >
      <Check />
    </button>
    <button
      type="button"
      class="sc-btn sc-btn--icon"
      :aria-label="translate('Cancelar')"
      :title="translate('Cancelar (Esc)')"
      @click="emit('close')"
    >
      <X />
    </button>
  </form>
</template>
<style scoped>
.inline-lyric {
  position: fixed;
  display: flex;
  flex-wrap: wrap;
  width: 236px;
  justify-content: center;
  align-items: center;
  z-index: 12;
  min-width: 0;
  padding: 5px;
  gap: 2px;
}
.sc-input {
  width: 160px;
  height: 30px;
  padding: 0 6px;
  font: 400 16px/24px var(--font-serif);
  text-align: center;
}
</style>
