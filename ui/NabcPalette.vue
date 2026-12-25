<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { type NabcUnit, changeAddition } from './nabcEdit'
import { character, nabcCatalog, palette, shapeNabc, type Tradition } from './nabc'

const props = defineProps<{ font: Tradition; unit?: NabcUnit; valid: boolean }>()
const emit = defineEmits<{ place: [key: string, replace: boolean]; edit: [code: string] }>()
const tabs = ['Básicos', 'Catálogo', 'Letras', 'Pontos']
const tab = ref(0)
const catalog = computed(() => nabcCatalog(props.font))
const basics = computed(() => palette.filter((key) => character(props.font, key)))
const search = ref('')
const family = ref('')
const page = ref(0)
const limit = 12
const results = computed(() =>
  catalog.value.neumes.filter(
    (key) => key.startsWith(family.value) && key.includes(search.value.trim()),
  ),
)
const buttons = computed(() =>
  tab.value === 0
    ? basics.value
    : results.value.slice(page.value * limit, (page.value + 1) * limit),
)
const letter = ref('lsc')
const positions = [
  'acima à esquerda',
  'acima',
  'acima à direita',
  'à esquerda',
  'ao centro',
  'à direita',
  'abaixo à esquerda',
  'abaixo',
  'abaixo à direita',
]
const editing = ref(-1)
const kind = ref('pp')
const marks = computed(
  () =>
    props.unit?.additions
      .map(({ code }, i) => ({ code, i }))
      .filter(({ code }) => (tab.value === 2 ? code.startsWith('l') : !code.startsWith('l'))) ?? [],
)
watch([() => props.unit, tab], () => {
  editing.value = -1
})
function pick(i: number) {
  editing.value = i
  const mark = props.unit?.additions[i]?.code
  if (!mark) return
  if (tab.value === 2) letter.value = mark.slice(0, -1)
  else kind.value = mark.slice(0, 2)
}
function candidate(code: string) {
  return props.unit ? changeAddition(props.unit, editing.value, code) : ''
}
function available(code: string) {
  if (!props.unit || (!props.valid && editing.value < 0)) return false
  const shape = shapeNabc(candidate(code), props.font, 24)
  return shape.units.length === 1 && !shape.unsupported.length
}
const points = computed(() =>
  catalog.value.puncta.filter((c) => c.startsWith(kind.value) && available(c)),
)
watch([search, family], () => (page.value = 0))
watch(
  () => props.font,
  () => {
    page.value = 0
    family.value = ''
    search.value = ''
    letter.value = 'lsc'
  },
)
</script>

<template>
  <div class="tabs">
    <button v-for="(label, i) in tabs" :key="label" :aria-pressed="tab === i" @click="tab = i">
      {{ label }}
    </button>
  </div>
  <template v-if="tab === 1">
    <div class="row">
      <select v-model="family" aria-label="Família NABC">
        <option value="">Todas</option>
        <option v-for="key in basics" :key="key" :value="key">{{ key }}</option>
      </select>
      <input
        v-model="search"
        type="search"
        aria-label="Filtrar catálogo NABC"
        placeholder="Filtrar por código"
        spellcheck="false"
      />
    </div>
    <div class="row">
      <button :disabled="page === 0" aria-label="Variantes anteriores" @click="page--">‹</button>
      <small aria-live="polite">{{
        results.length
          ? page * limit +
            1 +
            '–' +
            Math.min(results.length, (page + 1) * limit) +
            ' de ' +
            results.length
          : 'Nenhum resultado'
      }}</small>
      <button
        :disabled="(page + 1) * limit >= results.length"
        aria-label="Próximas variantes"
        @click="page++"
      >
        ›
      </button>
    </div>
  </template>
  <div v-if="tab >= 2 && marks.length" class="marks">
    <button :aria-pressed="editing === -1" @click="pick(-1)">Novo</button>
    <button
      v-for="{ code, i } in marks"
      :key="i"
      :aria-label="'Editar ' + code"
      :aria-pressed="editing === i"
      @click="pick(i)"
    >
      {{ code }}
    </button>
    <button v-if="editing >= 0" @click="emit('edit', candidate(''))">Remover sinal</button>
  </div>
  <template v-if="tab === 3">
    <div class="tabs">
      <button :aria-pressed="kind === 'pp'" @click="kind = 'pp'">Antes · pp</button>
      <button :aria-pressed="kind === 'su'" @click="kind = 'su'">Depois · su</button>
    </div>
    <div v-if="points.length" class="nabc-palette variants points">
      <button
        v-for="key in points"
        :key="key"
        :aria-label="'Usar ' + key"
        @click="emit('edit', candidate(key))"
      >
        <span :style="{ fontFamily: font }">{{ character(font, key) }}</span>{{ key }}
      </button>
    </div>
    <small v-else>Nenhuma combinação disponível. Selecione um neuma ou um sinal para trocar.</small>
  </template>
  <template v-else-if="tab === 2">
    <div class="row">
      <select v-model="letter" aria-label="Letra significativa ou tironiana">
        <option v-for="code in catalog.letters" :key="code" :value="code">{{ code }}</option>
      </select>
      <span class="letter" :style="{ fontFamily: font }">{{ character(font, letter) }}</span>
      <div class="positions">
        <button
          v-for="(name, i) in positions"
          :key="name"
          :title="name"
          :aria-label="letter + ' ' + name"
          :aria-pressed="unit?.additions[editing]?.code === letter + (i + 1)"
          :disabled="!available(letter + (i + 1))"
          @click="emit('edit', candidate(letter + (i + 1)))"
        >
          {{ i + 1 }}
        </button>
      </div>
    </div>
    <small>{{
      valid
        ? 'Escolha a posição no neuma selecionado. O centro exige um desenho próprio.'
        : 'Selecione um neuma reconhecido para acrescentar uma letra.'
    }}</small>
  </template>
  <template v-else>
    <div class="nabc-palette" :class="{ variants: tab === 1 }">
      <button
        v-for="key in buttons"
        :key="key"
        :title="key + ' · Shift para substituir o campo'"
        :aria-label="'Adicionar ' + key"
        @click="emit('place', key, $event.shiftKey)"
      >
        <span :style="{ fontFamily: font }">{{ character(font, key) }}</span>{{ key }}
      </button>
    </div>
    <small>Clique para acrescentar. Shift + clique substitui o campo. Use / para espaçar.</small>
  </template>
</template>
<style scoped>
.marks {
  display: flex;
  gap: 4px;
  flex-wrap: wrap;
}
.marks button,
.tabs button {
  padding: 5px 4px;
  font-size: 12px;
}
.points {
  max-height: 160px;
  overflow-y: auto;
}
.tabs,
.row {
  display: flex;
  gap: 5px;
  align-items: center;
  justify-content: space-between;
}
button,
input,
select {
  padding: 5px 8px;
  min-width: 0;
  background: #373d46;
  color: white;
  border: 1px solid transparent;
  border-radius: 4px;
}
.tabs button,
input {
  flex: 1;
}
button[aria-pressed='true'] {
  background: #264c76;
  border-color: #89baff;
}
small {
  color: #c8d0dd;
  line-height: 1.35;
}
.positions,
.nabc-palette {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 3px;
}
.positions,
.variants {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}
.nabc-palette button,
.letter {
  flex-direction: column;
  font-size: 10px;
  gap: 1px;
  padding: 3px 0;
  background: #f6f4ee;
  color: #35373e;
  overflow-wrap: anywhere;
}
.nabc-palette button:hover {
  background: #b9d6fc;
}
.nabc-palette span {
  font-size: 16px;
  line-height: 22px;
}
.letter {
  font-size: 28px;
  padding: 8px;
  border-radius: 4px;
}
</style>
