<script setup lang="ts">
import { t as translate } from './i18n'
import { LayoutTemplate, RotateCcw, Ruler } from '@lucide/vue'
import { LyricIcon, PorrectusIcon, ScoreIcon, TitleIcon } from './scoreIcons'
import { clampSize, colors, defaults, limits, sliders, type Engraving } from './engraving'
import { computed } from 'vue'
import { musicFonts } from './fonts'
import { pixelBases } from './layout'
import ColorField from './ColorField.vue'
import TextStyles from './TextStyles.vue'
import { textStyles } from './textStyles'
import HeadingFields from './HeadingFields.vue'
import type { HeaderChange } from './headings'
import { openSections, setSection } from './panelSections'
import type { Score } from './model'
import { nabcFonts, nabcPlacement, otherTradition, tradition, traditions } from './nabc'

const props = defineProps<{ score?: Score; busy?: boolean }>()
const emit = defineEmits<{ heading: [changes: HeaderChange[]]; data: [] }>()
const section = (name: string) => ({
  'data-appearance-section': name,
  open: openSections.value.includes(name),
  onToggle: (event: Event) => setSection(name, (event.target as HTMLDetailsElement).open),
})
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
const blocks = [
  { name: 'Título e subtítulo', icon: TitleIcon, roles: ['title', 'subtitle', 'commentary'] },
  { name: 'Textos', icon: LyricIcon, roles: ['lyric', 'initial', 'mode', 'above'] },
] as const
const sized: string[] = Object.values(textStyles).map((text) => text.size)
const dimensions = sliders.filter(([key]) => !sized.includes(key) && key !== 'nabcSize' && key !== 'chordSize')
const range = (key: string) => sliders.find((slider) => slider[0] === key)!
const tones = [
  ['rubricColor', 'Rubricas', 'Asteriscos, cruzes e trechos em cor'],
  ['symbolColor', '℣ ℟ Ⱥ', 'Com o ponto que os acompanha'],
] as const
const inks = colors.filter(([key]) => key === 'staffColor' || key === 'musicColor')
const ancient = colors.filter(([key]) => key === 'gallColor' || key === 'laonColor')
type Dimension = keyof ReturnType<typeof pixelBases>
function pixels(key: Dimension) {
  return Number(((style.value[key] * bases.value[key]) / 100).toFixed(2))
}
function update(event: Event, key: Dimension) {
  const field = event.target as HTMLInputElement
  if (Number.isFinite(field.valueAsNumber)) {
    const percent = (field.valueAsNumber / bases.value[key]) * 100
    style.value[key] = clampSize(key, percent)
  }
  field.value = String(pixels(key))
}
function resizeNabc(event: Event) {
  const field = event.target as HTMLInputElement
  if (Number.isFinite(field.valueAsNumber))
    style.value.nabcSize = clampSize('nabcSize', field.valueAsNumber)
  field.value = String(style.value.nabcSize)
}
</script>

<template>
  <div class="engraving dense">
    <slot>
      <button class="sc-btn sc-btn--elevated" @click="style = { ...defaults }">
        <RotateCcw />{{ translate('Restaurar padrão') }}
      </button>
    </slot>
    <details v-for="block in blocks" :key="block.name" v-bind="section(block.name)">
      <summary><component :is="block.icon" />{{ block.name }}</summary>
      <template v-if="block.name === 'Título e subtítulo'">
        <label>{{ translate('Mostrar na partitura') }} <input type="checkbox" v-model="style.title" /></label>
        <HeadingFields
          v-if="score"
          :score="score"
          :disabled="!!busy"
          @change="emit('heading', $event)"
          @more="emit('data')"
        />
      </template>
      <TextStyles v-model="style" :roles="block.roles" :lines="score?.lines" />
      <template v-if="block.name === 'Textos'">
        <label>{{ translate('Mostrar cifras') }} <input type="checkbox" v-model="style.chords" /></label>
        <label>{{ translate('Cor das cifras') }} <ColorField v-model="style.chordColor" :label="translate('Cor das cifras')" /></label>
        <label>{{ translate('Tamanho das cifras') }} <input type="number" step="any" :value="pixels('chordSize')" @change="update($event, 'chordSize')" /> px</label>
        <label v-for="[key, label, detail] in tones" :key="key">
          <span>{{ label }}<small>{{ detail }}</small></span>
          <ColorField v-model="style[key]" :label="translate('Cor: ') + label" />
        </label>
      </template>
    </details>
    <details v-bind="section('Pauta e notas')">
      <summary><ScoreIcon />{{ translate('Pauta e notas') }}</summary>
      <label
        >{{ translate('Notação') }}
        <select v-model="style.musicFont">
          <option v-for="name in musicFonts" :key="name" :value="name">
            {{ name[0].toUpperCase() + name.slice(1).replace('-op', ' OP') }}
          </option>
        </select>
      </label>
      <label v-for="[key, label] in inks" :key="key">
        {{ label }} <ColorField v-model="style[key]" :label="translate('Cor: ') + label" />
      </label>
    </details>
    <details v-bind="section('Composição')">
      <summary><LayoutTemplate />{{ translate('Composição') }}</summary>
      <label
        >{{ translate('Capitular') }}
        <select v-model="style.initialLines">
          <option value="0">{{ translate('Na letra') }}</option>
          <option value="1">{{ translate('Uma pauta') }}</option>
          <option value="2">{{ translate('Duas pautas') }}</option>
        </select>
      </label>
      <label
        >{{ translate('Alinhar pela') }}
        <select v-model="style.centering">
          <option value="vowel">{{ translate('Vogal') }}</option>
          <option value="syllable">{{ translate('Sílaba') }}</option>
          <option value="firstletter">{{ translate('Primeira letra') }}</option>
        </select>
      </label>
      <label>
        {{ translate('Ligadura de elisão') }}
        <select v-model="style.lyricTie">
          <option value="undertie">{{ translate('Ligadura inferior') }}</option>
          <option value="overtie">{{ translate('Ligadura superior') }}</option>
          <option value="doubletie">{{ translate('Ligadura dupla') }}</option>
        </select>
      </label>
      <label
        >{{ translate('Última pauta') }}
        <select v-model="style.lastLine">
          <option value="full">{{ translate('Completa') }}</option>
          <option value="short">{{ translate('Abreviada') }}</option>
          <option value="justify">{{ translate('Justificada') }}</option>
        </select>
      </label>
      <label
        >{{ translate('Modo') }}
        <select v-model="style.mode">
          <option value="lower">{{ translate('Minúsculas') }}</option>
          <option value="upper">{{ translate('Maiúsculas') }}</option>
          <option value="hidden">{{ translate('Oculto') }}</option>
        </select>
      </label>
      <label>{{ translate('Linhas da pauta') }} <input type="checkbox" v-model="style.staff" /></label>
      <label>{{ translate('Notas e sinais') }} <input type="checkbox" v-model="style.notes" /></label>
      <label>{{ translate('Claves') }} <input type="checkbox" v-model="style.clef" /></label>
      <label>{{ translate('Custos no fim da pauta') }} <input type="checkbox" v-model="style.custos" /></label>
    </details>
    <details v-bind="section('Dimensões e espaços')">
      <summary><Ruler />{{ translate('Dimensões e espaços') }}</summary>
      <p>
        {{ translate('Pixels a 100% de zoom. A escala usa a distância entre linhas da pauta. O controle cobre a faixa usual; no campo, vale também um número maior ou menor.') }}
      </p>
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
    <details v-bind="section('Notações antigas')">
      <summary><PorrectusIcon />{{ translate('Notações antigas · NABC') }}</summary>
      <label
        >{{ translate('Exibição') }}
        <select v-model="style.nabcMode" :aria-label="translate('Exibição de NABC')">
          <option value="auto">{{ translate('Automática') }}</option>
          <option value="above">{{ translate('Uma linha acima') }}</option>
          <option value="below">{{ translate('Uma linha abaixo') }}</option>
          <option value="triplex">Triplex</option>
          <option value="hidden">{{ translate('Sem NABC') }}</option>
        </select>
      </label>
      <p v-if="style.nabcMode === 'auto'">
        {{ translate('Uma linha fica acima da pauta. Com duas, o Notker usa a disposição Triplex.') }}
      </p>
      <template v-if="style.nabcMode === 'triplex' || style.nabcMode === 'auto'">
        <label
          >{{ style.nabcMode === 'auto' ? translate('Triplex ↑') : 'Acima' }}
          <select v-model="style.nabcTop" :aria-label="translate('Notação acima da pauta no Triplex')">
            <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
          </select>
        </label>
        <label
          >{{ style.nabcMode === 'auto' ? translate('Triplex ↓') : 'Abaixo' }}
          <select v-model="bottom" :aria-label="translate('Notação abaixo da pauta no Triplex')">
            <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
          </select>
        </label>
      </template>
      <label v-else-if="style.nabcMode !== 'hidden'"
        >{{ translate('Tradição') }}
        <select v-model="style.nabcSingle" :aria-label="translate('Tradição da linha única')">
          <option value="auto">{{ translate('1ª disponível') }}</option>
          <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
        </select>
      </label>
      <div v-if="score && style.nabcMode !== 'hidden'" class="nabc-preview" role="status">
        <template v-if="placement.above || placement.below">
          <span v-if="style.nabcMode === 'triplex' && fonts.length === 1"
            >{{ translate('Só há uma linha nesta peça.') }}</span
          >
          <span v-if="placement.above">{{ traditions[placement.above] }} {{ translate('acima da pauta') }}</span>
          <span v-if="placement.below">{{ traditions[placement.below] }} {{ translate('abaixo da pauta') }}</span>
        </template>
        <span v-else-if="fonts.length"
          >{{ translate('Esta peça só tem') }} {{ traditions[fonts[0]] }}{{ translate('. Selecione “1ª disponível” para exibir essa linha.') }}</span
        >
        <span v-else>{{ translate('Esta peça ainda não tem notação NABC.') }}</span>
      </div>
      <label
        >{{ translate('1º campo') }}
        <select v-model="style.firstNabc" :aria-label="translate('Tradição do primeiro campo GABC')">
          <option value="auto">{{ translate('Automática') }}</option>
          <option v-for="(name, font) in traditions" :key="font" :value="font">{{ name }}</option>
        </select>
      </label>
      <p v-if="style.firstNabc === 'auto' && score && fonts.length">
        {{ translate('Nesta peça:') }} {{ traditions[tradition(score, style, 0)] }}{{ translate(', pelos códigos usados.') }}
      </p>
      <label v-for="key in ['gallAlignment', 'laonAlignment'] as const" :key="key">
        {{ key === 'gallAlignment' ? 'São Galo' : 'Laon' }}
        <select
          v-model="style[key]"
          :aria-label="translate('Alinhamento de ') + (key === 'gallAlignment' ? 'São Galo' : 'Laon')"
        >
          <option value="full">{{ translate('Com letras') }}</option>
          <option value="neume">{{ translate('Corpo do neuma') }}</option>
        </select>
      </label>
      <div class="slider">
        <label for="range-nabcSize">{{ translate('Tamanho dos neumas') }}</label>
        <input
          type="number"
          :min="limits('nabcSize')[0]"
          :max="limits('nabcSize')[1]"
          :value="style.nabcSize"
          :aria-label="translate('Tamanho dos neumas, em porcentagem')"
          @change="resizeNabc"
        />
        %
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
        {{ translate('Cor de') }} {{ label }} <ColorField v-model="style[key]" :label="translate('Cor: ') + label" />
      </label>
      <p>{{ translate('O segundo campo usa a outra tradição. A posição das linhas não altera o GABC.') }}</p>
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
select {
  width: 60%;
}
label small {
  display: block;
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
