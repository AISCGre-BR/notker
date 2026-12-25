<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { ArrowDown, ArrowUp, Replace, X } from '@lucide/vue'
import type { Span } from './gabcPositions'
import { findGabc, replaceGabc } from './gabcSearch'

const props = defineProps<{ text: string; disabled: boolean }>()
const emit = defineEmits<{ match: [span?: Span]; edit: [text: string]; close: [] }>()
const visible = ref(false)
const replacing = ref(false)
const input = ref<HTMLInputElement>()
const query = ref('')
const replacement = ref('')
const offset = ref(0)
const regex = ref(false)
const ignoreCase = ref(false)
const result = computed(() => findGabc(props.text, query.value, regex.value, ignoreCase.value))
const hits = computed(() => result.value.hits)
const index = computed(() => hits.value.findIndex((hit) => hit.start === offset.value))
function show(i: number) {
  const n = hits.value.length
  if (!n) return emit('match')
  const hit = hits.value[(i + n) % n]
  offset.value = hit.start
  emit('match', [hit.start, hit.end])
}
function nearest() {
  const i = hits.value.findIndex((hit) => hit.start >= offset.value)
  show(i < 0 ? 0 : i)
}
async function open(replace: boolean, selected: string, start: number) {
  visible.value = true
  replacing.value = replace
  if (selected) query.value = selected
  offset.value = start
  await nextTick()
  input.value?.focus()
  input.value?.select()
  nearest()
}
function close() {
  visible.value = false
  emit('match')
  emit('close')
}
function next(back = false) {
  if (!visible.value) return open(false, '', 0)
  if (index.value < 0) return nearest()
  show(index.value + (back ? -1 : 1))
}
function toggleRegex() {
  regex.value = !regex.value
  nearest()
}
function toggleCase() {
  ignoreCase.value = !ignoreCase.value
  nearest()
}
function changeQuery(event: Event) {
  query.value = (event.target as HTMLInputElement).value
  offset.value = 0
  nearest()
}
async function replace(all: boolean) {
  if (props.disabled || index.value < 0) return
  const start = offset.value
  const selected = all ? hits.value : [hits.value[index.value]]
  const updated = replaceGabc(props.text, selected, replacement.value, regex.value)
  emit('edit', updated)
  offset.value = all
    ? 0
    : start + Math.max(1, selected[0].end - start + updated.length - props.text.length)
  await nextTick()
  nearest()
}
defineExpose({ visible, open, close, next })
</script>

<template>
  <div v-if="visible" class="search" role="search" aria-label="Busca no GABC">
    <div>
      <input
        ref="input"
        placeholder="Localizar"
        aria-label="Localizar texto"
        :value="query"
        @input="changeQuery"
        @keydown.enter.prevent="next($event.shiftKey)"
      />
      <button
        title="Expressão regular"
        :aria-pressed="regex"
        @click="toggleRegex"
      >
        .*
      </button>
      <button
        title="Ignorar maiúsculas/minúsculas"
        :aria-pressed="ignoreCase"
        @click="toggleCase"
      >
        Aa
      </button>
      <span role="status">{{ hits.length ? index + 1 + '/' + hits.length : '0' }}</span>
      <button title="Anterior (Shift+F3)" :disabled="!hits.length" @click="next(true)">
        <ArrowUp :size="14" />
      </button>
      <button title="Próximo (F3)" :disabled="!hits.length" @click="next()">
        <ArrowDown :size="14" />
      </button>
      <button
        title="Substituir (Ctrl+H)"
        :aria-expanded="replacing"
        @click="replacing = !replacing"
      >
        <Replace :size="14" />
      </button>
      <button title="Fechar busca (Esc)" @click="close"><X :size="14" /></button>
    </div>
    <p v-if="result.error" role="alert">{{ result.error }}</p>
    <div v-if="replacing">
      <input
        aria-label="Substituir por"
        placeholder="Substituir por"
        :value="replacement"
        @input="replacement = ($event.target as HTMLInputElement).value"
        @keydown.enter.prevent="replace(false)"
      />
      <button
        title="Substituir ocorrência"
        :disabled="disabled || index < 0"
        @click="replace(false)"
      >
        Substituir
      </button>
      <button
        title="Substituir todas as ocorrências"
        :disabled="disabled || index < 0"
        @click="replace(true)"
      >
        Todas
      </button>
    </div>
  </div>
</template>
<style scoped>
.search {
  padding: 6px 8px;
  background: #272c35;
  font-size: 12px;
}
.search > div {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 3px;
}
.search > div + div {
  margin-top: 5px;
}
input {
  flex: 1;
  min-width: 60px;
  width: 0;
  border: 1px solid #424a56;
  padding: 5px;
  border-radius: 4px;
  background: #1b1e24;
  user-select: text;
}
button {
  padding: 5px;
  font-size: 12px;
}
button[aria-pressed='true'] {
  background: #345480;
  color: white;
}
p {
  color: #ffb3a5;
  margin: 4px;
}
span {
  color: #b7c4d5;
  font-variant-numeric: tabular-nums;
}
</style>
