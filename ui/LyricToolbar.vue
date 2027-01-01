<script setup lang="ts">
import { inject, nextTick, ref } from 'vue'
import { t as translate } from './i18n'
import { dotted, formats, formatLyric, lyricSymbols, lyricTies } from './markup'
import { symbolDot } from './preferences'
const props = defineProps<{ field: () => HTMLInputElement | null | undefined; disabled: boolean }>()
const value = defineModel<string>({ required: true })
const dot = inject(symbolDot, ref(true))
async function insert(key: string) {
  const input = props.field()
  if (!input) return
  const result = formatLyric(value.value, input.selectionStart ?? 0, input.selectionEnd ?? 0, key, dot.value)
  value.value = result.value
  await nextTick()
  input.focus()
  input.setSelectionRange(result.start, result.end)
}
</script>
<template>
  <div role="toolbar" :aria-label="translate('Formatação e símbolos da sílaba')" @mousedown.prevent>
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
      v-for="(tie, key) in lyricTies"
      :key="key"
      :disabled="disabled"
      :title="translate(tie.label)"
      :aria-label="translate(tie.label)"
      @click="insert(String(key))"
    >{{ tie.symbol }}</button>
    <button
      type="button"
      v-for="(symbol, key) in lyricSymbols"
      :key="key"
      :disabled="disabled"
      :title="translate('Inserir ') + symbol"
      @click="insert(String(key))"
    >
      {{ symbol }}{{ dot && dotted.includes(String(key)) ? '.' : '' }}
    </button>
  </div>
</template>
<style scoped>
div {
  display: flex;
  gap: 2px;
  flex-wrap: wrap;
  margin-bottom: 8px;
}
button {
  min-width: 28px;
  height: 28px;
  padding: 2px 5px;
  font: 400 16px/1 var(--font-serif);
}
.b {
  font-weight: bold;
}
.i {
  font-style: italic;
}
.c {
  color: var(--rubric);
}
.ul {
  text-decoration: underline;
}
.sc {
  font-variant: small-caps;
}
</style>
