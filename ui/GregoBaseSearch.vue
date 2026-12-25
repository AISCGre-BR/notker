<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'

defineProps<{ busy: boolean; notice: string }>()
const emit = defineEmits<{ open: [id: number]; close: [] }>()

type Hit = {
  id: number
  incipit: string
  usage: string
  mode: string
  version: string
  source: string
}
type Found = { date: string; warning: string | null; total: number; hits: Hit[] }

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
  <div class="gregobase-back" @pointerdown.self="emit('close')">
    <section role="dialog" aria-modal="true" aria-label="Buscar no GregoBase">
      <header>
        <strong>Buscar no GregoBase</strong>
        <button @click="emit('close')">Começar sem buscar</button>
      </header>
      <input ref="input" v-model="query" placeholder="Ex.: puer natus introit" />
      <p class="status" role="status">
        <span v-if="loading">Buscando… (o primeiro download do dia pode demorar)</span>
        <span v-else-if="found">
          Base de {{ found.date.split('-').reverse().join('/') }}
          <template v-if="query.trim()"> · {{ found.total }} resultado(s)</template>
          <template v-if="found.total > found.hits.length">
            · mostrando {{ found.hits.length }}, refine a busca
          </template>
        </span>
        <button :disabled="loading" @click="search(true)">Atualizar base</button>
      </p>
      <p v-if="error || notice" role="alert">{{ error || notice }}</p>
      <p v-else-if="found?.warning" role="alert">{{ found.warning }}</p>
      <ul>
        <li v-for="hit in found?.hits" :key="hit.id">
          <button :disabled="busy" @click="emit('open', hit.id)">
            <b>{{ hit.incipit }}</b>
            <span>
              {{
                [hit.usage, hit.mode && 'modo ' + hit.mode, hit.version, hit.source]
                  .filter(Boolean)
                  .join(' · ')
              }}
            </span>
          </button>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.gregobase-back {
  position: fixed;
  inset: 0;
  z-index: 9;
  display: grid;
  place-items: center;
  background: #0007;
}
section {
  width: min(720px, 92vw);
  height: 80vh;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 16px 20px;
  background: #292c32;
  color: #e3e6ee;
  border-radius: 10px;
}
header,
.status {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  margin: 0;
}
input {
  padding: 8px 10px;
}
button {
  padding: 4px 10px;
  background: #ffffff14;
}
ul {
  flex: 1;
  overflow: auto;
  margin: 0;
  padding: 0;
  list-style: none;
}
li button {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  width: 100%;
  margin-bottom: 4px;
  text-align: left;
}
li span {
  font-size: 12px;
  opacity: 0.7;
}
</style>
