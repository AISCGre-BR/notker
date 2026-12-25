<script setup lang="ts">
import { RotateCcw } from '@lucide/vue'
import { defaults, colors, sliders, type Engraving } from './engraving'
import { computed, onMounted, ref } from 'vue'
import { fontRoles, musicFonts, textFonts } from './fonts'
import { pixelBases } from './layout'
import type { Score } from './model'
import { loadSystemFont, systemFonts } from './systemFonts'
import { nabcFonts, nabcPlacement, otherTradition, tradition, traditions } from './nabc'

const props = defineProps<{ score?: Score }>()
const style = defineModel<Engraving>({ required: true })
const bases = computed(() => pixelBases(style.value, props.score?.lines ?? 4))
const fonts = computed(() => (props.score ? nabcFonts(props.score, style.value) : []))
const placement = computed(() => nabcPlacement(fonts.value, style.value))
const bottom = computed({
  get: () => otherTradition(style.value.nabcTop),
  set: (font) => {
    style.value.nabcTop = otherTradition(font)
  },
})
const installed = ref<string[]>([])
const loading = ref(false)
const fontError = ref('')
// A fonte em uso aparece mesmo antes de a lista do sistema chegar.
const others = computed(() =>
  [...new Set([...installed.value, ...fontRoles.map(([key]) => style.value[key])])]
    .filter((name) => !textFonts.includes(name))
    .sort((a, b) => a.localeCompare(b)),
)
onMounted(async () => {
  try {
    installed.value = await systemFonts()
  } catch {
    fontError.value = 'Não foi possível listar as fontes do sistema.'
  }
})
async function pickFont(event: Event, key: (typeof fontRoles)[number][0]) {
  const field = event.target as HTMLSelectElement
  const name = field.value
  fontError.value = ''
  loading.value = true
  try {
    if (!textFonts.includes(name)) await loadSystemFont(name)
    style.value[key] = name
  } catch (error) {
    field.value = style.value[key]
    fontError.value =
      typeof error === 'string' ? error : `Não foi possível usar a fonte ${name}.`
  } finally {
    loading.value = false
  }
}
type Dimension = keyof ReturnType<typeof pixelBases>
function pixels(key: Dimension) {
  return Number(((style.value[key] * bases.value[key]) / 100).toFixed(2))
}
function update(event: Event, key: Dimension, min: number, max: number) {
  const field = event.target as HTMLInputElement
  if (Number.isFinite(field.valueAsNumber)) {
    style.value[key] = Math.min(
      max,
      Math.max(min, Math.round((field.valueAsNumber * 10000) / bases.value[key]) / 100),
    )
  }
  field.value = String(pixels(key))
}
</script>

<template>
  <div class="engraving dense">
    <p>Os ajustes valem para todas as peças e para a exportação.</p>
    <button class="sc-btn sc-btn--elevated" @click="style = { ...defaults }">
      <RotateCcw />Restaurar padrão
    </button>
    <details open>
      <summary>Fontes</summary>
      <label
        >Notação
        <select v-model="style.musicFont">
          <option v-for="name in musicFonts" :key="name" :value="name">
            {{ name[0].toUpperCase() + name.slice(1).replace('-op', ' OP') }}
          </option>
        </select>
      </label>
      <label v-for="[key, label] in fontRoles" :key="key"
        >{{ label }}
        <select :value="style[key]" :disabled="loading" @change="pickFont($event, key)">
          <optgroup label="Do Notker">
            <option v-for="name in textFonts" :key="name">{{ name }}</option>
          </optgroup>
          <optgroup v-if="others.length" label="Do sistema">
            <option v-for="name in others" :key="name">{{ name }}</option>
          </optgroup>
        </select>
      </label>
      <p v-if="fontError" class="alert" role="alert">{{ fontError }}</p>
    </details>
    <details open>
      <summary>Notações antigas · NABC</summary>
      <label
        >Exibição
        <select v-model="style.nabcMode" aria-label="Exibição de NABC">
          <option value="auto">Automática</option>
          <option value="above">Uma linha acima</option>
          <option value="below">Uma linha abaixo</option>
          <option value="triplex">Triplex</option>
          <option value="hidden">Sem NABC</option>
        </select>
      </label>
      <p v-if="style.nabcMode === 'auto'">
        Uma linha fica acima da pauta. Com duas, o Notker usa a disposição Triplex.
      </p>
      <template v-if="style.nabcMode === 'triplex' || style.nabcMode === 'auto'">
        <label
          >{{ style.nabcMode === 'auto' ? 'Triplex ↑' : 'Acima' }}
          <select v-model="style.nabcTop" aria-label="Notação acima da pauta no Triplex">
            <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
          </select>
        </label>
        <label
          >{{ style.nabcMode === 'auto' ? 'Triplex ↓' : 'Abaixo' }}
          <select v-model="bottom" aria-label="Notação abaixo da letra no Triplex">
            <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
          </select>
        </label>
      </template>
      <label v-else-if="style.nabcMode !== 'hidden'"
        >Tradição
        <select v-model="style.nabcSingle" aria-label="Tradição da linha única">
          <option value="auto">1ª disponível</option>
          <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
        </select>
      </label>
      <div v-if="score && style.nabcMode !== 'hidden'" class="nabc-preview" role="status">
        <template v-if="placement.above || placement.below">
          <span v-if="style.nabcMode === 'triplex' && fonts.length === 1"
            >Só há uma linha nesta peça.</span
          >
          <span v-if="placement.above">{{ traditions[placement.above] }} acima da pauta</span>
          <span v-if="placement.below">{{ traditions[placement.below] }} abaixo da letra</span>
        </template>
        <span v-else-if="fonts.length"
          >Esta peça só tem {{ traditions[fonts[0]] }}. Selecione “1ª disponível” para exibir essa
          linha.</span
        >
        <span v-else>Esta peça ainda não tem notação NABC.</span>
      </div>
      <label
        >1º campo
        <select v-model="style.firstNabc" aria-label="Tradição do primeiro campo GABC">
          <option value="auto">Automática</option>
          <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
        </select>
      </label>
      <p v-if="style.firstNabc === 'auto' && score && fonts.length">
        Nesta peça: {{ traditions[tradition(score, style, 0)] }}, pelos códigos usados.
      </p>
      <label v-for="key in ['gallAlignment', 'laonAlignment'] as const" :key="key">
        {{ key === 'gallAlignment' ? 'São Galo' : 'Laon' }}
        <select
          v-model="style[key]"
          :aria-label="'Alinhamento de ' + (key === 'gallAlignment' ? 'São Galo' : 'Laon')"
        >
          <option value="full">Com letras</option>
          <option value="neume">Corpo do neuma</option>
        </select>
      </label>
      <p>O segundo campo usa a outra tradição. A posição das linhas não altera o GABC.</p>
    </details>
    <details open>
      <summary>Composição</summary>
      <label
        >Inicial
        <select v-model="style.initialLines">
          <option value="0">Na letra</option>
          <option value="1">Uma pauta</option>
          <option value="2">Duas pautas</option>
        </select>
      </label>
      <label
        >Alinhar pela
        <select v-model="style.centering">
          <option value="vowel">Vogal</option>
          <option value="syllable">Sílaba</option>
          <option value="firstletter">Primeira letra</option>
        </select>
      </label>
      <label
        >Última pauta
        <select v-model="style.lastLine">
          <option value="full">Completa</option>
          <option value="short">Abreviada</option>
          <option value="justify">Justificada</option>
        </select>
      </label>
      <label
        >Modo
        <select v-model="style.mode">
          <option value="lower">Minúsculas</option>
          <option value="upper">Maiúsculas</option>
          <option value="hidden">Oculto</option>
        </select>
      </label>
      <label>Título e parte litúrgica <input type="checkbox" v-model="style.title" /></label>
      <label>Linhas da pauta <input type="checkbox" v-model="style.staff" /></label>
      <label>Notas e sinais <input type="checkbox" v-model="style.notes" /></label>
      <label>Claves <input type="checkbox" v-model="style.clef" /></label>
      <label>Custos no fim da pauta <input type="checkbox" v-model="style.custos" /></label>
    </details>
    <details open>
      <summary>Dimensões e espaços</summary>
      <p>Pixels a 100% de zoom. A escala usa a distância entre linhas da pauta.</p>
      <div class="slider" v-for="[key, label, min, max] in sliders" :key="key">
        <label :for="'range-' + key">{{ label }}</label>
        <span>{{ +style[key].toFixed(1) }}%</span>
        <input
          type="number"
          step="any"
          :value="pixels(key)"
          :aria-label="label + ' em pixels'"
          @change="update($event, key, min, max)"
        />
        px
        <input
          :id="'range-' + key"
          type="range"
          v-model.number="style[key]"
          :min="min"
          :max="max"
          :step="5"
          :aria-label="label"
          :aria-valuetext="style[key] + '%'"
        />
      </div>
    </details>
    <details open>
      <summary>Cores</summary>
      <button
        class="sc-btn sc-btn--elevated"
        @click="style.staffColor = style.initialColor = style.rubricColor = '#e5352c'"
      >
        Aplicar vermelho do Gregorio
      </button>
      <label v-for="[key, label] in colors" :key="key">
        {{ label }} <input type="color" v-model="style[key]" />
      </label>
    </details>
  </div>
</template>

<style scoped>
.engraving {
  padding: 0 14px 18px;
}
p {
  margin: 8px 0;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}
.nabc-preview {
  display: grid;
  gap: 3px;
  margin: 6px 0;
  padding: 8px 10px;
  border-radius: var(--radius-sm);
  background: var(--lapis-wash);
  font-size: 12px;
  line-height: 16px;
}
.sc-btn {
  margin: 6px 0;
}
details {
  margin-top: 10px;
  border-top: 1px solid var(--rule-soft);
}
summary {
  margin: 0;
  font-size: 13px;
  padding: 12px 0 6px;
}
label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 34px;
}
input[type='color'] {
  width: 44px;
  height: 24px;
  padding: 2px;
  background: var(--surface);
  border: 1px solid var(--rule);
  border-radius: var(--radius-sm);
}
select {
  width: 60%;
}
.slider input[type='number'] {
  width: 62px;
  margin: 0 4px 0 auto;
}
.slider label {
  width: 100%;
  min-height: 24px;
}
.slider {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  margin: 10px 0;
}
.slider span {
  font-variant-numeric: tabular-nums;
  color: var(--ink-muted);
}
input[type='range'] {
  width: 100%;
  margin: 5px 0 0;
}
</style>
