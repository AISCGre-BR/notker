<script setup lang="ts">
import { Feather, LayoutTemplate, Music2, RotateCcw, Ruler, Type } from '@lucide/vue'
import { colors, defaults, sliders, type Engraving } from './engraving'
import { computed, onMounted, ref } from 'vue'
import { fontRoles, musicFonts, textFonts } from './fonts'
import { paperWidth, pixelBases } from './layout'
import FontPicker from './FontPicker.vue'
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
onMounted(async () => {
  try {
    installed.value = await systemFonts()
  } catch {
    fontError.value = 'Não foi possível listar as fontes do sistema.'
  }
})
type FontKey = (typeof fontRoles)[number][0]
async function pickFont(name: string, key: FontKey) {
  fontError.value = ''
  loading.value = true
  try {
    if (!textFonts.includes(name)) await loadSystemFont(name)
    style.value[key] = name
  } catch (error) {
    fontError.value =
      typeof error === 'string' ? error : `Não foi possível usar a fonte ${name}.`
  } finally {
    loading.value = false
  }
}
// Cada texto reúne fonte, tamanho e cor.
const texts = [
  { label: 'Letra', font: 'textFont', size: 'textSize', color: 'textColor' },
  { label: 'Título', font: 'titleFont', size: 'titleSize', color: 'titleColor' },
  { label: 'Capitular', font: 'initialFont', size: 'initialSize', color: 'initialColor' },
  { label: 'Modo', font: 'modeFont', size: 'modeSize', color: 'modeColor' },
] as const
const sized: string[] = texts.map((text) => text.size)
const dimensions = sliders.filter(([key]) => !sized.includes(key) && key !== 'nabcSize')
const range = (key: string) => sliders.find((slider) => slider[0] === key)!
const pointsPerPixel = (210 / 25.4) * (72 / paperWidth)
const points = (key: Dimension) => Number((pixels(key) * pointsPerPixel).toFixed(1))
const tones = [
  ['rubricColor', 'Rubricas', 'Asteriscos, cruzes, texto acima da pauta e trechos em cor'],
  ['symbolColor', '℣ ℟ Ⱥ', 'Com o ponto que os acompanha'],
] as const
const inks = colors.filter(([key]) => key === 'staffColor' || key === 'musicColor')
const ancient = colors.filter(([key]) => key === 'gallColor' || key === 'laonColor')
type Dimension = keyof ReturnType<typeof pixelBases>
function pixels(key: Dimension) {
  return Number(((style.value[key] * bases.value[key]) / 100).toFixed(2))
}
function update(event: Event, key: Dimension, unit = 1) {
  const field = event.target as HTMLInputElement
  const [, , min, max] = range(key)
  if (Number.isFinite(field.valueAsNumber)) {
    const percent = (field.valueAsNumber / unit / bases.value[key]) * 100
    style.value[key] = Math.min(max, Math.max(min, Math.round(percent * 100) / 100))
  }
  field.value = String(unit === 1 ? pixels(key) : points(key))
}
</script>

<template>
  <div class="engraving dense">
    <slot>
      <button class="sc-btn sc-btn--elevated" @click="style = { ...defaults }">
        <RotateCcw />Restaurar padrão
      </button>
    </slot>
    <details open>
      <summary><Type />Textos</summary>
      <div v-for="text in texts" :key="text.font" class="text" role="group" :aria-label="text.label">
        <b>{{ text.label }}</b>
        <FontPicker
          :label="'Fonte: ' + text.label"
          :font="style[text.font]"
          :installed="installed"
          :disabled="loading"
          @pick="pickFont($event, text.font)"
        />
        <span class="measure">
          <input
            type="number"
            step="0.5"
            :min="+((range(text.size)[2] * points(text.size)) / style[text.size]).toFixed(1)"
            :max="+((range(text.size)[3] * points(text.size)) / style[text.size]).toFixed(1)"
            :value="points(text.size)"
            :aria-label="'Tamanho: ' + text.label + ', em pontos'"
            @change="update($event, text.size, pointsPerPixel)"
          />pt
          <input v-model="style[text.color]" type="color" :aria-label="'Cor: ' + text.label" />
        </span>
      </div>
      <p v-if="fontError" class="alert" role="alert">{{ fontError }}</p>
      <label v-for="[key, label, detail] in tones" :key="key">
        <span>{{ label }}<small>{{ detail }}</small></span>
        <input v-model="style[key]" type="color" :aria-label="'Cor: ' + label" />
      </label>
    </details>
    <details open>
      <summary><Music2 />Pauta e notas</summary>
      <label
        >Notação
        <select v-model="style.musicFont">
          <option v-for="name in musicFonts" :key="name" :value="name">
            {{ name[0].toUpperCase() + name.slice(1).replace('-op', ' OP') }}
          </option>
        </select>
      </label>
      <label v-for="[key, label] in inks" :key="key">
        {{ label }} <input v-model="style[key]" type="color" :aria-label="'Cor: ' + label" />
      </label>
    </details>
    <details open>
      <summary><LayoutTemplate />Composição</summary>
      <label
        >Capitular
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
    <details>
      <summary><Ruler />Dimensões e espaços</summary>
      <p>Pixels a 100% de zoom. A escala usa a distância entre linhas da pauta.</p>
      <div class="slider" v-for="[key, label, min, max] in dimensions" :key="key">
        <label :for="'range-' + key">{{ label }}</label>
        <span>{{ +style[key].toFixed(1) }}%</span>
        <input
          type="number"
          step="any"
          :value="pixels(key)"
          :aria-label="label + ' em pixels'"
          @change="update($event, key)"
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
    <details>
      <summary><Feather />Notações antigas · NABC</summary>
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
      <div class="slider">
        <label for="range-nabcSize">Tamanho dos neumas</label>
        <span>{{ +style.nabcSize.toFixed(1) }}%</span>
        <input
          id="range-nabcSize"
          v-model.number="style.nabcSize"
          type="range"
          :min="range('nabcSize')[2]"
          :max="range('nabcSize')[3]"
          step="5"
        />
      </div>
      <label v-for="[key, label] in ancient" :key="key">
        Cor de {{ label }} <input v-model="style[key]" type="color" :aria-label="'Cor: ' + label" />
      </label>
      <p>O segundo campo usa a outra tradição. A posição das linhas não altera o GABC.</p>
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
summary .lucide {
  display: inline-block;
  margin: 0 7px 0 3px;
  vertical-align: -3px;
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
label > input[type='color'] {
  flex: none;
  margin-left: 8px;
}
label small {
  display: block;
}
.text {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 6px;
  padding: 6px 0;
}
.text > b {
  flex: 0 0 62px;
  font-size: 12px;
  font-weight: 600;
}
.measure {
  display: flex;
  flex: 1 0 100%;
  order: 1;
  align-items: center;
  gap: 4px;
  padding-left: 68px;
}
.measure input[type='number'] {
  width: 62px;
}
.measure input[type='color'] {
  margin-left: auto;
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
