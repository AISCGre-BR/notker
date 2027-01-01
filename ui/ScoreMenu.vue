<script setup lang="ts">
import { t as translate } from './i18n'
// Botão direito: só o que se faz com o que está sob o ponteiro. O resto fica na paleta e nos ajustes avançados.
import { computed, onMounted, ref } from 'vue'
import InkFields from './InkFields.vue'
import type { Ink } from './ink'
import type { InkKind } from './textInk'
import {
  groupControls,
  pitchNames,
  plainText,
  type Action,
  type ContextTarget,
  type Group,
  type Note,
} from './model'
const props = defineProps<{
  target: ContextTarget
  group: Group
  /** As notas a que o menu se aplica. */
  notes: Note[]
  /** Preenchido quando o clique foi em um texto. */
  text?: { kind: InkKind; ink: Ink; base: Required<Ink>; count: number }
  /** Ausente quando não há música depois da sílaba. */
  lineBreak?: 'add' | 'undo'
  busy: boolean
  notice: string
}>()
const emit = defineEmits<{
  close: []
  edit: [action: Action]
  ink: [patch: Ink]
  run: [
    command:
      | 'text'
      | 'lyric'
      | 'above'
      | 'translation'
      | 'comment'
      | 'break'
      | 'nabc'
      | 'options'
      | 'split'
      | 'appearance'
      | 'remove'
      | 'removeSign',
  ]
}>()
const box = ref<HTMLElement>()
const sign =
  props.target.ordinal === undefined ? undefined : groupControls(props.group)[props.target.ordinal]
const lyric = plainText(props.group.lyric)
const canSplit =
  !props.group.nabc && props.group.symbols.filter((s) => s.kind === 'note').length > 1
const names = {
  lyric: 'Letra',
  above: 'Texto acima da pauta',
  aboveNote: 'Texto acima da pauta',
  translation: 'Tradução',
}
const title = computed(() => {
  if (sign) return sign.kind === 'break' ? 'Quebra de linha' : 'Sinal da pauta'
  if (props.text)
    return props.text.count > 1 ? props.text.count + ' textos' : names[props.text.kind]
  if (props.target.nabc) return 'Neuma NABC'
  if (props.notes.length > 1) return props.notes.length + ' notas'
  const [note] = props.notes
  const pitch = note && (pitchNames[note.pitch ?? ''] || note.position)
  return [lyric, pitch].filter(Boolean).join(' · ') || 'Sílaba sem letra'
})
const held = (test: (note: Note) => unknown) => props.notes.some((note) => !!test(note))
const place = ref({ left: props.target.x + 6, top: props.target.y })
onMounted(() => {
  const el = box.value!
  const { width = 0, height = 0 } = el.getBoundingClientRect()
  place.value = {
    left: Math.max(
      5,
      props.target.x + 6 + width > window.innerWidth
        ? props.target.x - width - 6
        : props.target.x + 6,
    ),
    top: Math.max(5, Math.min(props.target.y - 12, window.innerHeight - height - 8)),
  }
  el.focus()
})
function arrows(event: KeyboardEvent) {
  const items = [
    ...(box.value?.querySelectorAll<HTMLElement>('button:enabled, input:enabled') ?? []),
  ]
  const back = event.key === 'ArrowUp' || (event.key === 'Tab' && event.shiftKey)
  if (!['ArrowUp', 'ArrowDown', 'Tab'].includes(event.key) || !items.length) return
  if (event.key !== 'Tab' && event.target instanceof HTMLInputElement) return
  event.preventDefault()
  const at = items.indexOf(document.activeElement as HTMLElement)
  items[
    at < 0 ? (back ? items.length - 1 : 0) : (at + (back ? -1 : 1) + items.length) % items.length
  ].focus()
}
</script>

<template>
  <div class="back" @pointerdown.self="emit('close')" @contextmenu.prevent.self="emit('close')">
    <section
      ref="box"
      class="popup sc-menu"
      role="dialog"
      :aria-label="translate('Menu da pauta')"
      tabindex="-1"
      :style="{ left: place.left + 'px', top: place.top + 'px' }"
      @contextmenu.prevent
      @keydown.stop="arrows"
      @keydown.esc.prevent="emit('close')"
    >
      <strong>{{ title }}</strong>
      <fieldset :disabled="busy">
        <button v-if="sign" @click="emit('run', 'removeSign')">
          {{ sign.kind === 'break' ? translate('Desfazer a quebra de linha') : translate('Remover sinal da pauta') }}
        </button>
        <template v-else-if="text">
          <button v-if="text.count === 1" @click="emit('run', 'text')">{{ translate('Editar…') }}</button>
          <div class="ink-row">
            <span>{{ translate('Cor e tamanho') }}</span>
            <InkFields
              :ink="text.ink"
              :base="text.base"
              :disabled="busy"
              @change="emit('ink', $event)"
            />
          </div>
          <button @click="emit('run', 'appearance')">{{ translate('Aparência…') }}</button>
          <hr />
          <button @click="emit('run', 'remove')">{{ translate('Apagar') }} <kbd>Delete</kbd></button>
        </template>
        <template v-else>
          <button v-if="target.nabc" @click="emit('run', 'nabc')">{{ translate('Editar neuma NABC…') }}</button>
          <template v-else>
            <div v-if="notes.length" class="signs">
              <button :aria-pressed="held((n) => n.mora)" @click="emit('edit', 'mora')">
                Mora
              </button>
              <button :aria-pressed="held((n) => n.horizontal)" @click="emit('edit', 'horizontal')">
                {{ translate('Episema H') }}
              </button>
              <button :aria-pressed="held((n) => n.vertical)" @click="emit('edit', 'vertical')">
                {{ translate('Episema V') }}
              </button>
            </div>
            <template v-if="notes.length < 2">
              <button @click="emit('run', 'lyric')">{{ translate('Editar letra') }} <kbd>F2</kbd></button>
              <button @click="emit('run', 'above')">{{ translate('Texto acima da pauta…') }}</button>
              <button @click="emit('run', 'translation')">{{ translate('Tradução…') }}</button>
              <button @click="emit('run', 'comment')">{{ translate('Comentário…') }}</button>
              <hr />
              <button v-if="notes.length" @click="emit('edit', 'insert')">
                {{ translate('Acrescentar nota') }} <kbd>Insert</kbd>
              </button>
              <button v-if="lineBreak" @click="emit('run', 'break')">
                {{ lineBreak === 'undo' ? translate('Desfazer a quebra de linha') : translate('Quebra de linha aqui') }}
                <kbd>Ctrl+Enter</kbd>
              </button>
            </template>
          </template>
          <template v-if="!target.nabc && notes.length === 1">
            <button v-if="canSplit" @click="emit('run', 'split')">{{ translate('Dividir sílaba…') }}</button>
            <button @click="emit('run', 'options')">{{ translate('Ajustes avançados da nota…') }}</button>
          </template>
          <template v-if="notes.length || target.nabc">
            <hr />
            <button @click="emit('run', 'remove')">{{ translate('Excluir') }} <kbd>Delete</kbd></button>
          </template>
        </template>
      </fieldset>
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
  width: 256px;
  padding: 8px;
  outline: none;
  font-size: 13px;
}
strong {
  display: block;
  overflow: hidden;
  padding: 2px 8px 6px;
  font: 500 15px/20px var(--font-serif);
  text-overflow: ellipsis;
  white-space: nowrap;
}
fieldset {
  min-width: 0;
  margin: 0;
  padding: 0;
  border: 0;
}
fieldset > button {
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
fieldset > button:is(:hover, :focus-visible) {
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
.signs {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 5px;
  padding: 0 4px 6px;
}
.signs button {
  min-width: 0;
  min-height: 28px;
  padding: 2px 4px;
  font-size: 12px;
  background: var(--piece);
  box-shadow: var(--piece-shadow);
}
.signs button[aria-pressed='true'] {
  color: var(--rubric-soft);
  background: var(--rubric-wash);
  box-shadow: 0 0 0 1px var(--rubric);
}
.ink-row {
  display: grid;
  gap: 4px;
  padding: 4px 8px;
}
.ink-row > span:first-child {
  color: var(--ink-soft);
  font-size: 12px;
}
</style>
