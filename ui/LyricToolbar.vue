<script setup lang="ts">
import { nextTick } from 'vue'
import { formats, formatLyric, lyricSymbols } from './markup'
const props = defineProps<{ field: () => HTMLInputElement | null | undefined; disabled: boolean }>()
const value = defineModel<string>({ required: true })
async function insert(key: string) {
  const input = props.field()
  if (!input) return
  const result = formatLyric(value.value, input.selectionStart ?? 0, input.selectionEnd ?? 0, key)
  value.value = result.value
  await nextTick()
  input.focus()
  input.setSelectionRange(result.start, result.end)
}
</script>
<template>
  <div role="toolbar" aria-label="Formatação e símbolos da sílaba" @mousedown.prevent>
    <button
      type="button"
      v-for="(label, key) in formats"
      :key="key"
      :disabled="disabled"
      :title="label"
      :aria-label="label"
      @click="insert(key)"
      :class="key"
    >
      {{ { b: 'N', i: 'I', e: 'El', c: 'A', ul: 'S', sc: 'Aa' }[key] }}
    </button>
    <button
      type="button"
      v-for="(symbol, key) in lyricSymbols"
      :key="key"
      :disabled="disabled"
      :title="'Inserir ' + symbol"
      @click="insert(String(key))"
    >
      {{ symbol }}
    </button>
  </div>
</template>
<style scoped>
div {
  display: flex;
  gap: 4px;
  flex-wrap: wrap;
  margin-bottom: 8px;
}
button {
  min-width: 28px;
  height: 28px;
  padding: 2px 5px;
  border-radius: 4px;
  background: #373d46;
  color: #eee;
  font:
    16px 'Latin Modern Roman',
    serif;
}
button:hover {
  background: #465876;
}
.b {
  font-weight: bold;
}
.i {
  font-style: italic;
}
.c {
  color: #ff8279;
}
.ul {
  text-decoration: underline;
}
.sc {
  font-variant: small-caps;
}
</style>
