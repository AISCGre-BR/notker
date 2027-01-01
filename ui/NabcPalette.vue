<script setup lang="ts">
import { t as translate } from './i18n'
import NeumeDrawing from './NeumeDrawing.vue'
import { describeNeume, matchesNeume, hiddenNeume, neumeCodes } from './neumeNames'
import { computed, ref, watch } from 'vue'
import { type NabcUnit, changeAddition } from './nabcEdit'
import { character, nabcCatalog, palette, shapeNabc, type Tradition } from './nabc'

const props = defineProps<{ font: Tradition; unit?: NabcUnit; valid: boolean }>()
const emit = defineEmits<{ place: [key: string, replace: boolean]; edit: [code: string] }>()
const tabs = ['Básicos', 'Catálogo', 'Letras', 'Pontos']
const tab = ref(0)
const catalog = computed(() => nabcCatalog(props.font))
const basics = computed(() => palette.filter((key) => character(props.font, key) && !hiddenNeume(props.font,key)))
const search = ref('')
const family = ref('')
const page = ref(0)
const limit = 12
const results = computed(() =>
  neumeCodes(props.font).filter(
    (key) => key.startsWith(family.value) && !hiddenNeume(props.font,key) && matchesNeume(props.font,key,search.value),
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
  <div class="sc-seg">
    <button v-for="(label, i) in tabs" :key="label" :aria-pressed="tab === i" @click="tab = i">
      {{ translate(label) }}
    </button>
  </div>
  <template v-if="tab === 1">
    <div class="row">
      <select v-model="family" :aria-label="translate('Família NABC')">
        <option value="">{{ translate('Todas') }}</option>
        <option v-for="key in basics" :key="key" :value="key">{{ key }}</option>
      </select>
      <input
        v-model="search"
        type="search"
        :aria-label="translate('Filtrar catálogo NABC')"
        :placeholder="translate('Código ou nome')"
        spellcheck="false"
      />
    </div>
    <div class="row">
      <button :disabled="page === 0" :aria-label="translate('Variantes anteriores')" @click="page--">‹</button>
      <small aria-live="polite">{{
        results.length
          ? page * limit +
            1 +
            '–' +
            Math.min(results.length, (page + 1) * limit) +
            ' de ' +
            results.length
          : translate('Nenhum resultado')
      }}</small>
      <button
        :disabled="(page + 1) * limit >= results.length"
        :aria-label="translate('Próximas variantes')"
        @click="page++"
      >
        ›
      </button>
    </div>
  </template>
  <div v-if="tab >= 2 && marks.length" class="marks">
    <button :aria-pressed="editing === -1" @click="pick(-1)">{{ translate('Novo') }}</button>
    <button
      v-for="{ code, i } in marks"
      :key="i"
      :aria-label="translate('Editar ') + code"
      :aria-pressed="editing === i"
      @click="pick(i)"
    >
      {{ code }}
    </button>
    <button v-if="editing >= 0" @click="emit('edit', candidate(''))">{{ translate('Remover sinal') }}</button>
  </div>
  <template v-if="tab === 3">
    <div class="sc-seg">
      <button :aria-pressed="kind === 'pp'" @click="kind = 'pp'">{{ translate('Antes · pp') }}</button>
      <button :aria-pressed="kind === 'su'" @click="kind = 'su'">{{ translate('Depois · su') }}</button>
    </div>
    <div v-if="points.length" class="nabc-palette variants points">
      <button
        v-for="key in points"
        :key="key"
        :aria-label="translate('Usar ') + key"
        @click="emit('edit', candidate(key))"
      >
        <NeumeDrawing :font="font" :code="key" />{{ key }}
      </button>
    </div>
    <small v-else>{{ translate('Nenhuma combinação disponível. Selecione um neuma ou um sinal para trocar.') }}</small>
  </template>
  <template v-else-if="tab === 2">
    <div class="row">
      <select v-model="letter" :aria-label="translate('Letra significativa ou tironiana')">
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
        ? translate('Escolha a posição no neuma selecionado. O centro exige um desenho próprio.')
        : translate('Selecione um neuma reconhecido para acrescentar uma letra.')
    }}</small>
  </template>
  <template v-else>
    <div class="nabc-palette" :class="{ variants: tab === 1 }">
      <button
        v-for="key in buttons"
        :key="key"
        :title="describeNeume(font,key).name + ' · ' + key + translate(' · Shift para substituir o campo')"
        :aria-label="translate('Adicionar ') + key"
        @click="emit('place', key, $event.shiftKey)"
      >
        <NeumeDrawing :font="font" :code="key" />{{ key }}
      </button>
    </div>
    <small>{{ translate('Clique para acrescentar. Shift + clique substitui o campo. Use / para espaçar.') }}</small>
  </template>
</template>
<style scoped>
.marks {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}
.points {
  max-height: 160px;
  overflow-y: auto;
}
.row {
  display: flex;
  gap: 6px;
  align-items: center;
  justify-content: space-between;
}
.sc-seg > button {
  flex: 1;
  padding: 0 4px;
  justify-content: center;
}
input {
  flex: 1;
}
.positions,
.nabc-palette {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 4px;
  /* As sombras das peças não podem ser cortadas pela rolagem. */
  padding: 1px;
}
.positions,
.variants {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}
.nabc-palette button {
  flex-direction: column;
  font-size: 10px;
  line-height: 12px;
  gap: 1px;
  padding: 3px 0;
  color: var(--ink-soft);
  overflow-wrap: anywhere;
}
.nabc-palette span {
  font-size: 16px;
  line-height: 22px;
  color: var(--ink);
}
.letter {
  font-size: 28px;
  line-height: 1;
  padding: 8px;
}
</style>
