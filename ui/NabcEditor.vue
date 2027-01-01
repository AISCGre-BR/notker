<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, ref, watch } from 'vue'
import { moveUnit, replaceUnit, heights } from './nabcEdit'
import NabcPalette from './NabcPalette.vue'
import { layerColor, shapeNabc, tradition, traditions, nabcPlacement, nabcFonts } from './nabc'
import type { Engraving } from './engraving'
import type { ContextTarget, Group, NabcUpdate, Operation, Score } from './model'

const props = defineProps<{
  group: Group
  score: Score
  target: ContextTarget
  engraving: Engraving
}>()
const emit = defineEmits<{ change: [op: Operation] }>()
const segments = props.group.segments ?? []
const notes = props.group.symbols.filter((s) => s.kind === 'note')
const segment = defineModel<number>('segment', { required: true })
const layer = ref(props.target.nabc?.layer ?? 0)
const fields = ref(segments.map((s) => [s.fields[0] ?? '', s.fields[1] ?? '']))
const value = computed({
  get: () => fields.value[segment.value][layer.value],
  set: (v: string) => {
    fields.value[segment.value][layer.value] = v
  },
})
const font = computed(() => tradition(props.score, props.engraving, layer.value))
const hidden = computed(() => {
  const fonts = nabcFonts(props.score, props.engraving)
  // Ao editar um campo ainda vazio, antecipe a disposição após aplicar.
  if (!fonts.includes(font.value)) fonts.splice(layer.value, 0, font.value)
  const { above, below } = nabcPlacement(fonts, props.engraving)
  return above !== font.value && below !== font.value
})
const run = computed(() => shapeNabc(value.value, font.value, 32))
const changes = computed(() => {
  const updates: NabcUpdate[] = []
  fields.value.forEach((row, segment) =>
    row.forEach((value, layer) => {
      if (value !== (segments[segment].fields[layer] ?? '')) updates.push({ segment, layer, value })
    }),
  )
  return updates
})
const current = computed(() => segments[segment.value])
const split = computed(() =>
  notes.filter(
    (n) => n.index > current.value.first && n.index < current.value.first + current.value.count,
  ),
)
const selected = ref(props.target.nabc?.unit)
const active = computed(() => Math.min(selected.value ?? Infinity, run.value.units.length - 1))
const activeIndex = computed({
  get: () => active.value,
  set: (index: number) => {
    selected.value = index
  },
})
const unit = computed(() => run.value.units[active.value])
const valid = computed(
  () => unit.value && !run.value.signs.some((s) => s.unit === active.value && s.missing),
)
watch([segment, layer], () => {
  selected.value = undefined
})
function place(key: string, replace: boolean) {
  value.value = replace ? key : value.value + key
  selected.value = undefined
}
function edit(code: string) {
  if (unit.value) value.value = replaceUnit(value.value, unit.value, code)
}
const directions = [
  { name: 'Esquerda', label: '←', x: -1, y: 0 },
  { name: 'Subir', label: '↑', x: 0, y: 1 },
  { name: 'Descer', label: '↓', x: 0, y: -1 },
  { name: 'Direita', label: '→', x: 1, y: 0 },
]
function shift(x: number, y: number) {
  value.value = moveUnit(value.value, unit.value, x, y) ?? value.value
}
const aligning = ref(false)
const left = computed(() => Math.min(segment.value, segments.length - 2))
const boundary = ref(0)
watch(
  left,
  (i) => {
    const count = segments[i]?.count ?? 0
    const total = count + (segments[i + 1]?.count ?? 0)
    boundary.value = Math.max(1, Math.min(count, total - 1))
  },
  { immediate: true },
)
const pair = computed(() => {
  const a = segments[left.value],
    b = segments[left.value + 1]
  if (!a || !b) return
  const pitches = notes
    .filter((n) => n.index >= a.first && n.index < b.first + b.count)
    .map((n) => n.position)
    .join('')
  const layers = Array.from({ length: Math.min(2, props.score.nabcLines ?? 0) }, (_, i) => ({
    name: traditions[tradition(props.score, props.engraving, i)],
    first: a.fields[i] ?? '',
    second: b.fields[i] ?? '',
  }))
  return { a, b, pitches, layers }
})
function align(count: number | null) {
  emit('change', { type: 'alignNabc', group: props.target.group, left: left.value, count })
}
function label(i: number) {
  const s = segments[i]
  const text = notes
    .filter((n) => n.index >= s.first && n.index < s.first + s.count)
    .map((n) => n.position)
    .join('')
  return 'Segmento ' + (i + 1) + ' · ' + (text || 'sem notas')
}
</script>
<template>
  <div v-if="segments.length" class="ancient">
    <select v-model.number="segment" :aria-label="translate('Segmento da sílaba')">
      <option v-for="(_, i) in segments" :key="i" :value="i">{{ label(i) }}</option>
    </select>
    <button
      v-if="segments.length > 1 || split.length"
      :disabled="!!changes.length"
      :aria-expanded="aligning"
      @click="aligning = !aligning"
    >
      {{ aligning ? translate('Voltar à transcrição') : translate('Ajustar alinhamento') }}
    </button>
    <template v-if="!aligning">
      <div class="sc-seg">
        <button v-for="i in [0, 1]" :key="i" :aria-pressed="layer === i" @click="layer = i">
          {{ traditions[tradition(score, engraving, i)] }}
        </button>
      </div>
      <svg
        class="sample"
        :viewBox="
          [
            run.left - 6,
            run.top - 6,
            Math.max(42, run.right - run.left + 12),
            run.bottom - run.top + 12,
          ].join(' ')
        "
        :font-family="font"
        :fill="layerColor(engraving, font)"
        font-size="32"
        :aria-label="translate('Prévia NABC')"
      >
        <text
          v-for="(sign, i) in run.signs"
          :key="i"
          :class="{ chosen: sign.unit === active && run.units.length > 1 }"
          @click="selected = sign.unit"
          :font-family="sign.missing ? 'serif' : undefined"
          :x="sign.x"
          :y="sign.y"
        >
          {{ sign.char }}
        </text>
      </svg>
      <div class="field">
        <input
          v-model="value"
          @input="selected = undefined"
          :aria-label="translate('Transcrição NABC')"
          :placeholder="translate('Campo vazio')"
          spellcheck="false"
        /><button @click="value = ''">{{ translate('Limpar') }}</button>
      </div>
      <small v-if="run.unsupported.length" role="alert"
        >{{ translate('Sem desenho para') }} {{ run.unsupported.join(', ') }}{{ translate('. O código será preservado e aparecerá como ?.') }}</small
      >
      <small v-if="hidden">{{ translate('Camada oculta em Aparência.') }}</small>
      <div v-if="unit" class="field">
        <select v-model.number="activeIndex" :aria-label="translate('Neuma do campo NABC')">
          <option v-for="(u, i) in run.units" :key="i" :value="i">
            {{ i + 1 }} · {{ u.code }}
          </option>
        </select>
        <button
          v-for="d in directions"
          :key="d.name"
          :aria-label="d.name + ' neuma NABC'"
          :title="d.name"
          :disabled="!valid || unit.bases.some((b) => !heights[b.level + d.y])"
          @click="shift(d.x, d.y)"
        >
          {{ d.label }}
        </button>
      </div>
      <NabcPalette :font="font" :unit="unit" :valid="!!valid" @edit="edit" @place="place" />
      <button
        class="apply sc-btn sc-btn--filled"
        :disabled="!changes.length"
        @click="emit('change', { type: 'nabc', group: target.group, updates: changes })"
      >
        {{ translate('Aplicar NABC') }}
      </button>
    </template>
    <small v-else-if="(score.nabcLines ?? 0) > 2"
      >{{ translate('Ajuste peças com mais de duas camadas na aba Código.') }}</small
    >
    <template v-else>
      <small
        >{{ translate('A letra e a ordem das notas serão preservadas. O agrupamento das notas quadradas pode mudar.') }}</small
      >
      <template v-if="pair">
        <strong>{{ translate('Segmentos') }} {{ left + 1 }} e {{ left + 2 }}</strong>
        <template
          v-if="
            pair.pitches.length > 1 && (pair.pitches.length > 2 || !pair.a.count || !pair.b.count)
          "
        >
          <select v-model.number="boundary" :aria-label="translate('Nova divisão das notas')">
            <option v-for="i in pair.pitches.length - 1" :key="i" :value="i">
              {{ pair.pitches.slice(0, i) }} | {{ pair.pitches.slice(i) }}
            </option>
          </select>
          <small v-for="item in pair.layers" :key="item.name">
            {{ item.name }} · {{ item.first || '—' }} | {{ item.second || '—' }}
          </small>
          <button
            :disabled="!boundary || boundary >= pair.pitches.length || boundary === pair.a.count"
            @click="align(boundary)"
          >
            {{ translate('Mover divisão') }}
          </button>
        </template>
        <strong>{{ translate('Após a união ·') }} {{ pair.pitches || 'sem notas' }}</strong>
        <small v-for="item in pair.layers" :key="item.name">
          {{ item.name }} · {{ [item.first, item.second].filter(Boolean).join('/') || '—' }}
        </small>
        <button @click="align(null)">{{ translate('Unir segmentos') }}</button>
      </template>
      <template v-if="split.length">
        <strong>{{ translate('Separar o segmento') }} {{ segment + 1 }}</strong>
        <small>{{ translate('As transcrições ficam no primeiro trecho.') }}</small>
        <button
          v-for="n in split"
          :key="n.index"
          @click="emit('change', { type: 'splitNabc', index: n.index })"
        >
          {{ translate('Separar antes da nota') }} {{ n.index + 1 }} ({{ n.position }})
        </button>
      </template>
    </template>
  </div>
  <small v-else>{{ translate('Insira uma nota antes de editar a transcrição.') }}</small>
</template>
<style scoped>
.ancient {
  display: grid;
  gap: 8px;
  min-width: 0;
  grid-template-columns: minmax(0, 1fr);
}
.field {
  display: flex;
  gap: 6px;
}
.sample text {
  cursor: pointer;
}
.sample text:hover,
.sample .chosen {
  fill: var(--sheet-hover);
}
.field select,
.field input {
  flex: 1;
}
.sc-seg > button {
  flex: 1;
  justify-content: center;
}
.apply {
  position: sticky;
  bottom: 0;
}
/* Sobre a transcrição, o botão inativo precisa continuar opaco. */
.apply:disabled {
  opacity: 1;
  color: var(--ink-muted);
  background: var(--parchment-deep);
  box-shadow: none;
}
.sample {
  height: 54px;
  width: 100%;
  background: white;
  border-radius: var(--radius-sm);
  box-shadow: 0 0 0 1px var(--rule-soft);
}
strong {
  overflow-wrap: anywhere;
  color: var(--ink-soft);
  font-size: 12px;
}
small {
  display: block;
  overflow-wrap: anywhere;
}
small[role='alert'] {
  color: var(--warning);
}
</style>
