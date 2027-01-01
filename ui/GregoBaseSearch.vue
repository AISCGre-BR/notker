<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { invoke } from './timing'
import { History } from '@lucide/vue'
import ChantPreview from './ChantPreview.vue'
import CleanOptions from './CleanOptions.vue'
import { cleans, readClean, writeClean, type Clean } from './clean'
import { character } from './nabc'
import { forgetSearches, rememberSearch, searches, searchLabel, type Search } from './searches'

defineProps<{ busy: boolean; notice: string }>()
const emit = defineEmits<{ open: [id: number, clean: Clean]; close: [] }>()

type Hit = {
  id: number
  incipit: string
  usage: string
  mode: string
  version: string
  source: string
  nabc: boolean
}
type Found = { date: string; warning: string | null; total: number; hits: Hit[]; usages: string[] }

const neume = character('gregall', 'to')
const clean = ref(readClean())
watch(clean, writeClean)
const chosen = computed(() => cleans(clean.value))
const query = ref('')
const mode = ref('')
const notation = ref('')
const usage = ref('')
const found = ref<Found>()
const loading = ref(false)
const error = ref('')
const input = ref<HTMLInputElement>()
let timer: ReturnType<typeof setTimeout>
let settled: ReturnType<typeof setTimeout>
let generation = 0

const blank = computed(() => !query.value.trim() && !mode.value && !notation.value && !usage.value)
// Só entra na lista o que trouxe resultados.
let answered: Search | undefined
function remember() {
  clearTimeout(settled)
  if (answered) rememberSearch(answered)
  answered = undefined
}
function repeat(search: Search) {
  query.value = search.query
  usage.value = ''
  notation.value = ''
  mode.value = search.mode
  input.value?.focus()
}
function forget() {
  forgetSearches()
  input.value?.focus()
}

async function search(refresh = false) {
  const mine = ++generation
  const asked = { query: query.value, mode: mode.value }
  clearTimeout(settled)
  answered = undefined
  loading.value = true
  try {
    const result = await invoke<Found>('gregobase_search', {
      ...asked,
      notation: notation.value,
      usage: usage.value,
      refresh,
    })
    if (mine !== generation) return
    found.value = result
    error.value = ''
    if (result.total && !notation.value && !usage.value) {
      answered = asked
      // Uma pausa indica que a pessoa terminou de escrever.
      settled = setTimeout(remember, 2000)
    }
  } catch (e) {
    if (mine === generation) error.value = String(e)
  }
  if (mine === generation) loading.value = false
}
watch(query, () => {
  clearTimeout(timer)
  timer = setTimeout(search, 250)
})
watch([mode, notation, usage], () => {
  clearTimeout(timer)
  void search()
})
function key(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
}
onMounted(() => {
  window.addEventListener('keydown', key)
  input.value?.focus()
  void search()
})
onBeforeUnmount(() => {
  clearTimeout(timer)
  remember()
  window.removeEventListener('keydown', key)
})
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')">
    <section v-dialog class="sc-dialog" role="dialog" aria-modal="true" :aria-label="translate('Buscar no GregoBase')">
      <h2 class="sc-dialog__title">{{ translate('Buscar no GregoBase') }}</h2>
      <div class="terms">
        <input
          ref="input"
          v-model="query"
          class="sc-input"
          :aria-label="translate('Título, tipo, versão ou livro')"
          :placeholder="translate('Título, tipo ou livro. Ex.: puer natus graduale romanum')"
          @keydown.enter="remember"
        />
        <select v-model="usage" class="sc-select" :aria-label="translate('Tipo de canto')">
          <option value="">{{ translate('Todos os tipos') }}</option>
          <option v-for="label in found?.usages" :key="label" :value="label">{{ label }}</option>
        </select>
        <select v-model="mode" class="sc-select" :aria-label="translate('Modo')">
          <option value="">{{ translate('Todos os modos') }}</option>
          <option v-for="n in 8" :key="n" :value="String(n)">{{ translate('Modo') }} {{ n }}</option>
          <option value="outro">{{ translate('Outro ou sem modo') }}</option>
        </select>
        <select v-model="notation" class="sc-select" :aria-label="translate('Notação')">
          <option value="">{{ translate('Toda notação') }}</option>
          <option value="nabc">{{ translate('Com NABC') }}</option>
          <option value="plain">{{ translate('Sem NABC') }}</option>
        </select>
      </div>
      <p class="status" role="status">
        <span v-if="loading">{{ translate('Buscando… (o primeiro download do dia pode demorar)') }}</span>
        <span v-else-if="found">
          {{ translate('Base de') }} {{ found.date.split('-').reverse().join('/') }}
          <template v-if="!blank"> · {{ found.total }} {{ translate('resultado(s)') }}</template>
          <template v-if="found.total > found.hits.length">
            {{ translate('· mostrando') }} {{ found.hits.length }}{{ translate(', refine a busca') }}
          </template>
        </span>
        <button class="sc-btn" :disabled="loading" @click="search(true)">{{ translate('Atualizar base') }}</button>
      </p>
      <p v-if="error || notice" class="alert" role="alert">{{ error || notice }}</p>
      <p v-else-if="found?.warning" class="sc-note" role="alert">{{ found.warning }}</p>
      <details class="clean" open>
        <summary>
          {{ translate('Retirar sinais ao abrir') }}<span v-if="chosen" class="sc-badge sc-badge--rubric">{{ chosen }}</span>
        </summary>
        <CleanOptions v-model="clean" />
      </details>
      <section v-if="blank && searches.length" class="history" aria-labelledby="history-title">
        <div class="history-head">
          <h3 id="history-title">{{ translate('Últimas buscas') }}</h3>
          <button class="sc-btn" @click="forget">{{ translate('Limpar') }}</button>
        </div>
        <ul class="sc-list">
          <li v-for="item in searches" :key="item.mode + ':' + item.query">
            <button class="sc-list__row past" @click="repeat(item)">
              <History aria-hidden="true" /><span class="sc-list__name">{{ searchLabel(item) }}</span>
            </button>
          </li>
        </ul>
      </section>
      <ul v-else class="sc-list">
        <li v-for="hit in found?.hits" :key="hit.id">
          <button class="sc-list__row" :disabled="busy" @click="emit('open', hit.id, clean)">
            <span class="heading">
              <b class="sc-list__name">{{ hit.incipit }}</b>
              <small>#{{ hit.id }}</small>
              <span v-if="hit.nabc" class="sc-badge sc-badge--rubric" :title="translate('Tem notação NABC')">
                <span class="neume" aria-hidden="true">{{ neume }}</span>NABC
              </span>
            </span>
            <span class="sc-list__date">
              {{
                [hit.usage, hit.mode && 'modo ' + hit.mode, hit.version, hit.source]
                  .filter(Boolean)
                  .join(' · ')
              }}
            </span>
            <ChantPreview :id="hit.id" :clean="clean" />
          </button>
        </li>
      </ul>
      <div class="sc-dialog__actions">
        <button class="sc-btn sc-btn--elevated" @click="emit('close')">{{ translate('Fechar') }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overlay {
  z-index: 9;
}
.sc-dialog {
  width: min(720px, 100%);
  height: calc(100vh - 80px);
}
/* Deixe espaço para os resultados mesmo com as opções de abertura expandidas. */
@media (max-height: 680px) {
  .overlay { padding-block: 8px; }
  .sc-dialog {
    height: calc(100vh - 16px);
    max-height: calc(100vh - 16px);
    padding-block: 12px;
    gap: 6px;
  }
  .sc-dialog__actions { padding-top: 0; }
}
.terms {
  display: flex;
  gap: 8px;
}
.terms .sc-select { max-width: 24%; }
@media (max-width: 740px) {
  .terms { flex-wrap: wrap; }
  .terms .sc-input { flex-basis: 100%; }
  .terms .sc-select { flex: 1; max-width: 100%; min-width: 0; }
}
.terms .sc-input {
  flex: 1;
  min-width: 0;
}
.status {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  margin: 0;
  color: var(--ink-muted);
  font-size: 12px;
}
.status > button {
  margin-left: auto;
}
.sc-list {
  flex: 1;
  overflow: auto;
  margin: 0 -10px;
  padding: 0;
}
.sc-list__row {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0;
  width: 100%;
  border: 0;
  background: transparent;
  text-align: left;
}
.history {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-height: 0;
}
.history-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.history-head h3 {
  margin: 0;
  font-size: 13px;
}
.sc-list__row.past {
  flex-direction: row;
  align-items: center;
  gap: 8px;
}
.past .lucide {
  flex: none;
  width: 16px;
  height: 16px;
  color: var(--ink-muted);
}
.heading {
  display: flex;
  align-items: center;
  gap: 8px;
}
.clean {
  flex: none;
  max-height: 45vh;
  overflow-y: auto;
}
.clean summary {
  position: sticky;
  top: 0;
  background: var(--surface-high);
  cursor: pointer;
  padding: 4px 0 8px;
  font-size: 13px;
  font-weight: 600;
}
.clean summary .sc-badge {
  margin-left: 8px;
}
.sc-badge {
  gap: 5px;
}
.neume {
  font: 16px/1 gregall;
}
</style>
