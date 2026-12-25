<script setup lang="ts">
import { RotateCcw } from '@lucide/vue'
import { defaults, colors, sliders, type Engraving } from './engraving'
import { computed } from 'vue'
import { fontRoles, musicFonts, textFonts } from './fonts'
import { pixelBases } from './layout'
import type { Score } from './model'
import { nabcFonts, nabcPlacement, otherTradition, traditions } from './nabc'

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
  <div class="engraving">
    <p>Os ajustes valem para todas as peças e para a exportação.</p>
    <button class="reset" @click="style = { ...defaults }">
      <RotateCcw :size="14" />Restaurar padrão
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
        <select v-model="style[key]">
          <option v-for="name in textFonts" :key="name">{{ name }}</option>
        </select>
      </label>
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
          <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
        </select>
      </label>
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
        class="reset"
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
  font-size: 12px;
  accent-color: var(--blue);
}
p {
  line-height: 1.5;
  color: #b8bdc7;
}
.nabc-preview {
  display: grid;
  gap: 3px;
  margin: 6px 0;
  padding: 7px 9px;
  border-left: 2px solid var(--blue);
  background: #202227;
  line-height: 1.45;
}
.reset {
  color: var(--blue);
  padding: 6px 0;
}
details {
  margin-top: 10px;
  border-top: 1px solid #43464d;
}
summary {
  font-size: 13px;
  font-weight: 600;
  padding: 12px 0 6px;
  cursor: pointer;
}
label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 32px;
}
select,
input[type='color'] {
  background: #202227;
  border: 1px solid #43464d;
  border-radius: 4px;
  padding: 3px;
}
select {
  width: 65%;
}
.slider input[type='number'] {
  width: 62px;
  color: inherit;
  background: #202227;
  border: 1px solid #43464d;
  padding: 3px;
  border-radius: 4px;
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
  color: var(--blue);
}
input[type='range'] {
  width: 100%;
  margin: 5px 0 0;
}
</style>
