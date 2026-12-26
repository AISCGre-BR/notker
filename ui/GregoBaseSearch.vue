<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import ChantPreview from './ChantPreview.vue'
import CleanOptions from './CleanOptions.vue'
import { cleanKeys, readClean, writeClean, type Clean } from './clean'
import { character } from './nabc'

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
type Found = { date: string; warning: string | null; total: number; hits: Hit[] }

const neume = character('gregall', 'to')
const clean = ref(readClean())
watch(clean, writeClean)
const chosen = computed(() => cleanKeys.filter((key) => clean.value[key]).length)
const query = ref('')
const found = ref<Found>()
const loading = ref(false)
const error = ref('')
const input = ref<HTMLInputElement>()
let timer: ReturnType<typeof setTimeout>
let generation = 0

async function search(refresh = false) {
  const mine = ++generation
  loading.value = true
  try {
    const result = await invoke<Found>('gregobase_search', { query: query.value, refresh })
    if (mine !== generation) return
    found.value = result
    error.value = ''
  } catch (e) {
    if (mine === generation) error.value = String(e)
  }
  if (mine === generation) loading.value = false
}
watch(query, () => {
  clearTimeout(timer)
  timer = setTimeout(search, 250)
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
  window.removeEventListener('keydown', key)
})
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')">
    <section class="sc-dialog" role="dialog" aria-modal="true" aria-label="Buscar no GregoBase">
      <h2 class="sc-dialog__title">Buscar no GregoBase</h2>
      <input ref="input" class="sc-input" v-model="query" placeholder="Ex.: puer natus introit" />
      <p class="status" role="status">
        <span v-if="loading">Buscando… (o primeiro download do dia pode demorar)</span>
        <span v-else-if="found">
          Base de {{ found.date.split('-').reverse().join('/') }}
          <template v-if="query.trim()"> · {{ found.total }} resultado(s)</template>
          <template v-if="found.total > found.hits.length">
            · mostrando {{ found.hits.length }}, refine a busca
          </template>
        </span>
        <button class="sc-btn" :disabled="loading" @click="search(true)">Atualizar base</button>
      </p>
      <p v-if="error || notice" class="alert" role="alert">{{ error || notice }}</p>
      <p v-else-if="found?.warning" class="sc-note" role="alert">{{ found.warning }}</p>
      <details class="clean">
        <summary>
          Retirar sinais ao abrir<span v-if="chosen" class="sc-badge sc-badge--rubric">{{ chosen }}</span>
        </summary>
        <CleanOptions v-model="clean" />
      </details>
      <ul class="sc-list">
        <li v-for="hit in found?.hits" :key="hit.id">
          <button class="sc-list__row" :disabled="busy" @click="emit('open', hit.id, clean)">
            <span class="heading">
              <b class="sc-list__name">{{ hit.incipit }}</b>
              <span v-if="hit.nabc" class="sc-badge sc-badge--rubric" title="Tem notação NABC">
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
        <button class="sc-btn sc-btn--elevated" @click="emit('close')">Fechar</button>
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
.heading {
  display: flex;
  align-items: center;
  gap: 8px;
}
.clean {
  flex: none;
}
.clean summary {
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
