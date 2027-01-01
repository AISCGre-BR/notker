<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, nextTick, ref, watch } from 'vue'
import { ArrowDown, ArrowUp, Replace, X } from '@lucide/vue'
import type { Span } from './gabcPositions'
import { findGabc, replaceGabc, type SearchHit } from './gabcSearch'

import { shortcutDefaults, type Shortcuts } from './shortcuts'
const props = defineProps<{ text: string; disabled: boolean; shortcuts?: Shortcuts }>()
function actionTitle(label: string, id: string) {
  const key = (props.shortcuts ?? shortcutDefaults)[id]
  return translate(label) + (key ? ' (' + key + ')' : '')
}
const emit = defineEmits<{ match: [span?: Span]; hits: [items: SearchHit[]]; edit: [text: string]; close: [] }>()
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
watch(() => visible.value ? hits.value : [], (items) => emit('hits', items))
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
  <div v-if="visible" class="search dense" role="search" :aria-label="translate('Busca no GABC')">
    <div>
      <input
        ref="input"
        :placeholder="translate('Localizar')"
        :aria-label="translate('Localizar texto')"
        :value="query"
        @input="changeQuery"
        @keydown.enter.prevent="next($event.shiftKey)"
      />
      <button
        :title="translate('Expressão regular')"
        :aria-pressed="regex"
        @click="toggleRegex"
      >
        .*
      </button>
      <button
        :title="translate('Ignorar maiúsculas/minúsculas')"
        :aria-pressed="ignoreCase"
        @click="toggleCase"
      >
        Aa
      </button>
      <span role="status">{{ hits.length ? index + 1 + '/' + hits.length : '0' }}</span>
      <button :title="actionTitle(translate('Anterior'), 'code.previousMatch')" :disabled="!hits.length" @click="next(true)">
        <ArrowUp />
      </button>
      <button :title="actionTitle(translate('Próximo'), 'code.nextMatch')" :disabled="!hits.length" @click="next()">
        <ArrowDown />
      </button>
      <button
        :title="actionTitle('Substituir', 'code.replace')"
        :aria-expanded="replacing"
        @click="replacing = !replacing"
      >
        <Replace />
      </button>
      <button :title="translate('Fechar busca (Esc)')" @click="close"><X /></button>
    </div>
    <p v-if="result.error" role="alert">{{ result.error }}</p>
    <div v-if="replacing">
      <input
        :aria-label="translate('Substituir por')"
        :placeholder="translate('Substituir por')"
        :value="replacement"
        @input="replacement = ($event.target as HTMLInputElement).value"
        @keydown.enter.prevent="replace(false)"
      />
      <button
        :title="translate('Substituir ocorrência')"
        :disabled="disabled || index < 0"
        @click="replace(false)"
      >
        {{ translate('Substituir') }}
      </button>
      <button
        :title="translate('Substituir todas as ocorrências')"
        :disabled="disabled || index < 0"
        @click="replace(true)"
      >
        {{ translate('Todas') }}
      </button>
    </div>
  </div>
</template>
<style scoped>
.search {
  padding: 8px 12px;
  border-top: 1px solid var(--rule-soft);
}
.search > div {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px;
}
.search > div + div {
  margin-top: 6px;
}
input {
  flex: 1;
  min-width: 60px;
  width: 0;
}
p {
  color: var(--danger);
  margin: 4px;
}
span {
  color: var(--ink-muted);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}
</style>
