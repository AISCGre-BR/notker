<script setup lang="ts">
import { t as translate } from './i18n'
// Escreve o texto acima da pauta no próprio lugar em que se clicou.
import { computed, nextTick, onMounted, ref } from 'vue'
import { Check, Trash2, X } from '@lucide/vue'
import InkFields from './InkFields.vue'
import { annotationText } from './annotations'
import { readInk, stripInk, withInk, type Ink } from './ink'
const props = defineProps<{
  /** O texto que já existe ali, com a cor e o tamanho próprios. */
  source: string
  chordMode?: boolean
  /** Partes com formatação, que só o Código separa. */
  complex: boolean
  /** Textos já usados na peça e os mais comuns. */
  suggestions: string[]
  /** Cor e tamanho do último texto escrito, para os seguintes saírem iguais. */
  last: Ink
  base: Required<Ink>
  x: number
  y: number
  busy: boolean
  notice: string
}>()
const emit = defineEmits<{ close: []; save: [source: string] }>()
const initial = props.chordMode ? props.source : annotationText(props.source)
const text = ref(initial)
const ink = ref<Ink>(props.source ? readInk(props.source) : { ...props.last })
const field = ref<HTMLInputElement>()
const invalid = computed(() => (props.chordMode ? /[\[\]{}\\<>%$|&_^~]/ : /[()[\]{}\\<>%$|]/).exec(text.value)?.[0])
const place = {
  left: Math.max(8, Math.min(props.x - 12, window.innerWidth - 348)) + 'px',
  top: Math.max(8, Math.min(props.y - 48, window.innerHeight - 190)) + 'px',
}
const result = computed(() => props.chordMode ? text.value.trim() : withInk(text.value.trim(), ink.value, false))
onMounted(() => {
  field.value?.focus()
  field.value?.select()
})
function save() {
  if (props.complex || result.value === props.source) return emit('close')
  if (!invalid.value && !props.busy) emit('save', result.value)
}
/** Um clique fora guarda o que foi escrito. */
function leave() {
  if (text.value.trim() && !invalid.value) save()
  else emit('close')
}
/** Depois da cor, Enter ainda grava o texto. */
async function paint(patch: Ink) {
  ink.value = { ...ink.value, ...patch }
  await nextTick()
  field.value?.focus()
}
function suggest(source: string) {
  text.value = props.chordMode ? source : annotationText(source)
  if (!props.chordMode && stripInk(source) !== source) ink.value = readInk(source)
  save()
}
</script>

<template>
  <div class="back" @pointerdown.self="leave" @contextmenu.self.prevent="emit('close')">
    <form
      class="above-box sc-menu"
      role="dialog"
      :aria-label="translate(chordMode ? 'Cifra' : 'Texto acima da pauta')"
      novalidate
      :style="place"
      @submit.prevent="save"
      @keydown.stop
      @keydown.esc.prevent="emit('close')"
    >
      <p v-if="complex">
        {{ translate('Este texto tem formatação ou mais de uma parte. Edite-o em Código para não perdê-las.') }}
      </p>
      <template v-else>
        <div class="line">
          <input
            ref="field"
            v-model="text"
            class="sc-input"
            :aria-label="translate(chordMode ? 'Cifra' : 'Texto acima da pauta')"
            :placeholder="chordMode ? 'C#m7/G#' : 'Ex.: Schola'"
            autocomplete="off"
            :style="{ color: chordMode ? undefined : ink.color ?? base.color }"
            :disabled="busy"
          />
          <button
            class="sc-btn sc-btn--icon sc-btn--tonal"
            :aria-label="translate('Aplicar')"
            :title="translate('Aplicar (Enter)')"
            :disabled="busy || !!invalid"
          >
            <Check />
          </button>
          <button
            v-if="initial"
            type="button"
            class="sc-btn sc-btn--icon sc-btn--danger"
             :aria-label="translate(chordMode ? 'Apagar a cifra' : 'Apagar o texto')"
            :title="translate(chordMode ? 'Apagar a cifra' : 'Apagar o texto')"
            :disabled="busy"
            @click="emit('save', '')"
          >
            <Trash2 />
          </button>
          <button
            type="button"
            class="sc-btn sc-btn--icon"
            :aria-label="translate('Cancelar')"
            :title="translate('Cancelar (Esc)')"
            @click="emit('close')"
          >
            <X />
          </button>
        </div>
        <div class="line chips">
          <button
            v-for="item in suggestions"
            :key="item"
            type="button"
            :style="{ color: readInk(item).color }"
            :disabled="busy"
            @click="suggest(item)"
          >
            {{ chordMode ? item : annotationText(item) }}
          </button>
        </div>
        <InkFields v-if="!chordMode" :ink="ink" :base="base" :disabled="busy" @change="paint" />
      </template>
      <p v-if="invalid" class="alert" role="alert">
        {{ translate('Retire o sinal') }} {{ invalid }}{{ translate('. O GABC o usa com outro sentido.') }}
      </p>
      <p v-else-if="notice" class="alert" role="alert">{{ translate(notice) }}</p>
    </form>
  </div>
</template>

<style scoped>
.back {
  position: fixed;
  inset: 0;
  z-index: 15;
}
.above-box {
  position: fixed;
  display: grid;
  gap: 8px;
  width: 340px;
  padding: 8px;
}
.line {
  display: flex;
  align-items: center;
  gap: 4px;
}
.line .sc-input {
  flex: 1;
  min-width: 0;
  font: italic 400 17px/24px var(--font-serif);
}
.chips {
  flex-wrap: wrap;
}
.chips button {
  min-height: 26px;
  padding: 2px 9px;
  font: italic 400 14px/20px var(--font-serif);
  border: 1px solid var(--rule);
  border-radius: 13px;
  box-shadow: none;
}
p {
  margin: 0;
  font-size: 13px;
}
</style>
