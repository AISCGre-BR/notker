<script setup lang="ts">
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
    class="inline-lyric"
    :style="{
      left: Math.max(6, Math.min(x - 85, windowWidth() - 236)) + 'px',
      top: Math.max(6, Math.min(y - 18, windowHeight() - 112)) + 'px',
    }"
    @keydown.stop="key"
    @submit.prevent="emit('save', text)"
    @pointerdown.stop
  >
    <LyricToolbar v-model="text" :field="field" :disabled="busy" />
    <input
      ref="input"
      aria-label="Sílaba na pauta"
      v-model="text"
      :disabled="busy"
      autocomplete="off"
    />
    <button title="Aplicar (Enter)" :disabled="busy">✓</button>
    <button type="button" title="Cancelar (Esc)" @click="emit('close')">×</button>
  </form>
</template>
<style scoped>
.inline-lyric {
  position: fixed;
  display: flex;
  flex-wrap: wrap;
  width: 222px;
  justify-content: center;
  z-index: 12;
  padding: 3px;
  gap: 2px;
  background: #24364e;
  border-radius: 6px;
  box-shadow: 0 3px 12px #0005;
}
input {
  width: 145px;
  font-size: 16px;
  text-align: center;
  border: 0;
  padding: 4px;
  color: #15191d;
  background: white;
  border-radius: 3px;
}
button {
  width: 27px;
  font-size: 17px;
  color: white;
}
</style>
