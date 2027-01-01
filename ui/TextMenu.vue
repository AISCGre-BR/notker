<script setup lang="ts">
import { t as translate } from './i18n'
// Menu da capitular, do modo e dos cabeçalhos: o estilo do texto que está sob o ponteiro.
import { nextTick, onMounted, ref, watch } from 'vue'
import TextStyles from './TextStyles.vue'
import { textStyles, type SheetText } from './textStyles'
import type { Engraving } from './engraving'
const props = defineProps<{
  role: SheetText
  x: number
  y: number
  /** A letra da capitular como está no texto. Sem ela, o campo não aparece. */
  letter?: string
  lines: number
  /** O estilo está guardado na partitura. */
  own: boolean
  busy: boolean
  notice: string
}>()
const style = defineModel<Engraving>({ required: true })
const emit = defineEmits<{
  close: []
  letter: [letter: string]
  run: [command: 'text' | 'appearance' | 'remove']
}>()
const box = ref<HTMLElement>()
const opened = Date.now()
const place = ref({ left: props.x + 12, top: props.y })
/** Mantém o menu dentro da janela, também quando a lista de fontes o faz crescer. */
function fit() {
  const { width = 0, height = 0 } = box.value?.getBoundingClientRect() ?? {}
  const right = props.x + 12 + width > window.innerWidth - 8
  place.value = {
    left: Math.max(8, right ? props.x - width - 12 : props.x + 12),
    top: Math.max(8, Math.min(props.y - 12, window.innerHeight - height - 8)),
  }
}
onMounted(() => {
  fit()
  box.value?.focus()
})
watch(() => style.value.initialLines, () => nextTick(fit))
/** Evita fechar o menu por um toque residual do gesto que o abriu. */
function leave() {
  if (Date.now() - opened > 400) emit('close')
}
function write(event: Event) {
  const field = event.target as HTMLInputElement
  const letter = field.value.trim()
  if (/^\p{L}$/u.test(letter)) {
    if (letter !== props.letter) emit('letter', letter)
  } else field.value = props.letter ?? ''
}
function key(event: KeyboardEvent) {
  if (event.key !== 'Delete' || event.target !== box.value || props.busy) return
  event.preventDefault()
  emit('run', 'remove')
}
</script>

<template>
  <div class="back" @pointerdown.self="leave" @contextmenu.prevent.self="emit('close')">
    <section
      ref="box"
      class="popup sc-menu"
      role="dialog"
      :aria-label="textStyles[role].label"
      tabindex="-1"
      :style="{ left: place.left + 'px', top: place.top + 'px' }"
      @click="nextTick(fit)"
      @keydown.stop="key"
      @keydown.esc.prevent="emit('close')"
    >
      <div v-if="role === 'initial'" class="dense">
        <label v-if="letter">
          {{ translate('Letra') }}
          <input
            class="letter"
            :value="letter"
            maxlength="2"
            :aria-label="translate('Letra da capitular')"
            autocomplete="off"
            spellcheck="false"
            :disabled="busy"
            @focus="($event.target as HTMLInputElement).select()"
            @change="write"
            @keydown.enter.prevent="($event.target as HTMLInputElement).blur()"
          />
        </label>
        <label>
          {{ translate('Ocupa') }}
          <select v-model="style.initialLines" :aria-label="translate('Pautas da capitular')">
            <option value="0">{{ translate('Na letra') }}</option>
            <option value="1">{{ translate('Uma pauta') }}</option>
            <option value="2">{{ translate('Duas pautas') }}</option>
          </select>
        </label>
      </div>
      <TextStyles v-model="style" :roles="[role]" :lines="lines" />
      <p>{{ own ? translate('O estilo vale só para esta partitura.') : translate('O estilo vale para todas as partituras.') }}</p>
      <hr />
      <button :disabled="busy" @click="emit('run', 'text')">
        {{ role === 'initial' ? translate('Editar a letra da sílaba…') : 'Editar…' }}
      </button>
      <button @click="emit('run', 'appearance')">{{ translate('Aparência…') }}</button>
      <hr />
      <button :disabled="busy" @click="emit('run', 'remove')">
        {{ role === 'initial' ? translate('Tirar a capitular') : 'Apagar' }} <kbd>Delete</kbd>
      </button>
      <p v-if="notice" class="alert" role="alert">{{ notice }}</p>
    </section>
  </div>
</template>

<style scoped>
.back {
  position: fixed;
  inset: 0;
  z-index: 15;
}
.popup {
  position: fixed;
  width: 272px;
  max-height: calc(100vh - 16px);
  overflow-y: auto;
  padding: 8px;
  outline: none;
  font-size: 13px;
}
.popup > div {
  padding: 0 8px;
}
label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 32px;
}
select {
  width: 60%;
}
.letter {
  width: 44px;
  text-align: center;
}
p {
  margin: 2px 8px 6px;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}
.popup > button {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  min-height: 30px;
  padding: 4px 8px;
  background: none;
  box-shadow: none;
  text-align: left;
}
.popup > button:is(:hover, :focus-visible) {
  background: var(--rubric-wash);
}
kbd {
  color: var(--ink-muted);
  font: inherit;
  font-size: 12px;
}
hr {
  margin: 5px 8px;
  border: 0;
  border-top: 1px solid var(--rule-soft);
}
</style>
