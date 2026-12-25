<script setup lang="ts">
import LyricToolbar from './LyricToolbar.vue'
import { computed, nextTick, onMounted, ref, shallowReactive } from 'vue'
import { Check, ChevronLeft, ChevronRight, ClipboardPaste, X } from '@lucide/vue'
import { distribute, type lyricFields, type LyricChange } from './lyrics'
import { pitchNames } from './model'

const props = defineProps<{
  fields: ReturnType<typeof lyricFields>
  start: number
  busy: boolean
  save: (changes: LyricChange[]) => Promise<boolean | undefined>
  notice: string
}>()
const emit = defineEmits<{ close: [note?: number] }>()
const dialog = ref<HTMLDialogElement>()
const input = ref<HTMLTextAreaElement>()
const active = ref(props.start)
// O salvamento atualiza a peça enquanto o menu ainda está aberto.
const fields = shallowReactive([...props.fields])
const originalCount = fields.length
const draft = ref<LyricChange[]>(
  fields.map(({ group, lyric, joined }) => ({ group, lyric, joined })),
)
const current = computed(() => draft.value[active.value])
const activeInput = () =>
  dialog.value?.querySelector<HTMLInputElement>('[data-field="' + active.value + '"]')
const pitches = computed(() =>
  fields[active.value].notes.map((n) => pitchNames[n.pitch ?? ''] ?? n.position).join(' · '),
)
const pasted = ref('')
const pasting = ref(false)
const error = ref('')
const passage = computed(() => distribute(pasted.value, fields, active.value))
const changes = computed(() =>
  draft.value.filter(
    (field, i) =>
      i >= originalCount || field.lyric !== fields[i].lyric || field.joined !== fields[i].joined,
  ),
)
const changed = computed(() => !!changes.value.length || !!pasted.value.trim())
defineExpose({ changed })

async function focus(i: number) {
  if (!draft.value[i]) return
  active.value = i
  await nextTick()
  const field = dialog.value?.querySelector<HTMLInputElement>('[data-field="' + i + '"]')
  field?.focus()
  field?.select()
}
onMounted(() => {
  dialog.value?.showModal()
  focus(active.value)
})

function close(note?: number) {
  dialog.value?.close()
  emit('close', note)
}
async function startPaste() {
  pasting.value = true
  await nextTick()
  input.value?.focus()
}
function cancelPaste() {
  pasted.value = ''
  pasting.value = false
  focus(active.value)
}
function cancel() {
  if (props.busy) return
  if (pasting.value) cancelPaste()
  else close()
}
function fill() {
  const { changes, error: invalid } = passage.value
  if (invalid || !changes.length) return
  const byGroup = new Map(changes.map((c) => [c.group, c]))
  for (const field of draft.value) {
    const update = byGroup.get(field.group)
    if (!update) continue
    field.lyric = update.lyric
    if (field.group !== changes[0].group) field.joined = update.joined
  }
  error.value = ''
  cancelPaste()
}
async function apply() {
  if (props.busy) return
  if (pasting.value) return fill()
  const invalid = draft.value.findIndex(
    (field, i) =>
      field.lyric !== fields[i].lyric &&
      (field.lyric.trim() !== field.lyric || /[()%\n\r]/.test(field.lyric)),
  )
  if (invalid >= 0) {
    error.value = 'Remova espaços nas extremidades, parênteses e o sinal de %.'
    return focus(invalid)
  }
  if (!changes.value.length || (await props.save(changes.value))) {
    close(fields[active.value].notes[0]?.index)
  } else {
    error.value = props.notice
  }
}
function keydown(event: KeyboardEvent) {
  if (event.isComposing || event.altKey) return
  if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
    event.preventDefault()
    return apply()
  }
  if (!(event.target instanceof HTMLInputElement) || event.target.type !== 'text') return
  if (event.ctrlKey || event.metaKey) {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
    event.preventDefault()
    focus(active.value + (event.key === 'ArrowLeft' ? -1 : 1))
  } else if (event.key === '-' || event.key === ' ') {
    event.preventDefault()
    if (event.repeat) return
    // Como na colagem, pule rubricas e mantenha o separador fora da letra.
    let next = active.value + 1
    while (fields[next] && !fields[next].musical) next++
    const joined = event.key === '-'
    if (!fields[next]) {
      const group = fields[next - 1].group + 1
      fields.push({ group, lyric: '', joined, musical: true, notes: [] })
      draft.value.push({ group, lyric: '', joined, append: true })
    } else {
      draft.value[next].joined = joined
    }
    focus(next)
  }
}
</script>

<template>
  <dialog
    ref="dialog"
    class="sc-dialog"
    aria-labelledby="lyrics-heading" @cancel.prevent="cancel" @keydown="keydown">
    <div class="heading">
      <h2 id="lyrics-heading" class="sc-dialog__title">Editar texto</h2>
      <button
        class="sc-btn sc-btn--icon"
        title="Fechar (Esc)"
        aria-label="Fechar" @click="cancel" :disabled="busy">
        <X />
      </button>
    </div>
    <div class="controls">
      <button
        class="sc-btn sc-btn--icon"
        title="Sílaba anterior (Ctrl + ←)"
        aria-label="Sílaba anterior"
        :disabled="!active || pasting || busy"
        @click="focus(active - 1)"
      >
        <ChevronLeft />
      </button>
      <span>Sílaba {{ active + 1 }} de {{ fields.length }}</span>
      <button
        class="sc-btn sc-btn--icon"
        title="Próxima sílaba (Ctrl + →)"
        aria-label="Próxima sílaba"
        :disabled="active === fields.length - 1 || pasting || busy"
        @click="focus(active + 1)"
      >
        <ChevronRight />
      </button>
      <span class="pitches" :title="pitches">{{ pitches }}</span>
      <button
        v-if="!pasting"
        class="sc-btn sc-btn--elevated"
        :disabled="busy || !fields[active].musical"
        @click="startPaste"
      >
        <ClipboardPaste />Colar trecho
      </button>
    </div>

    <LyricToolbar
      v-if="current && !pasting"
      v-model="current.lyric"
      :field="activeInput"
      :disabled="busy"
    />
    <div class="fields" @input="error = ''">
      <label
        v-for="(field, i) in draft"
        :key="field.group"
        :class="{ joined: i > 0 && field.joined, active: active === i }"
      >
        <span aria-hidden="true">{{ field.lyric || '·' }}</span>
        <input
          v-model="field.lyric"
          type="text"
          size="1"
          :data-field="i"
          :aria-label="'Sílaba ' + (i + 1)"
          placeholder="·"
          :disabled="busy || pasting"
          autocomplete="off"
          spellcheck="false"
          @focus="active = i"
        />
      </label>
    </div>

    <div class="passage" v-if="pasting">
      <label for="passage">Colar a partir da sílaba {{ active + 1 }}</label>
      <textarea
        class="sc-textarea"
        ref="input"
        id="passage"
        v-model="pasted"
        rows="3"
        placeholder="Om-nes qui in Chri-sto"
      />
      <p v-if="passage.error" class="alert" role="alert">{{ passage.error }}</p>
      <p v-else class="hint">
        Use hífen entre sílabas, espaço entre palavras e _ para deixar um grupo sem letra.
      </p>
      <div class="sc-dialog__actions">
        <button class="sc-btn sc-btn--elevated" @click="cancelPaste">Voltar</button>
        <button
          class="sc-btn sc-btn--filled"
          @click="fill"
          :disabled="!!passage.error || !passage.changes.length"
        >
          Distribuir {{ passage.changes.length || '' }}
          {{ passage.changes.length === 1 ? 'sílaba' : 'sílabas' }}
        </button>
      </div>
    </div>
    <template v-else>
      <label class="join">
        <input type="checkbox" v-model="current.joined" :disabled="busy || active === 0" />
        Unir à sílaba anterior na mesma palavra
      </label>
      <p v-if="error" role="alert" class="alert">{{ error }}</p>
      <div class="sc-dialog__actions">
        <p class="hint">Hífen une sílabas · Espaço inicia palavra · Ctrl + ←/→ navega</p>
        <button class="sc-btn sc-btn--elevated" @click="cancel" :disabled="busy">Cancelar</button>
        <button
          class="sc-btn sc-btn--filled"
          title="Aplicar alterações (Ctrl+Enter)"
          @click="apply"
          :disabled="busy"
        >
          <Check />Aplicar
        </button>
      </div>
    </template>
  </dialog>
</template>

<style scoped>
dialog {
  color: inherit;
  border: 0;
  width: min(720px, 92vw);
  max-height: 92vh;
  margin-top: 40px;
}
dialog:not([open]) {
  display: none;
}
dialog::backdrop {
  background: color-mix(in srgb, var(--ink) 18%, transparent);
}
.heading,
.controls,
.join {
  display: flex;
  align-items: center;
  gap: 8px;
}
.heading h2 {
  margin-right: auto;
}
.controls {
  color: var(--ink-soft);
  font-size: 13px;
}
.pitches {
  color: var(--ink-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  flex: 1;
}
.fields {
  display: flex;
  flex-wrap: wrap;
  align-content: flex-start;
  row-gap: 10px;
  max-height: min(38vh, 340px);
  overflow: auto;
  background: var(--parchment-deep);
  box-shadow: var(--inset);
  border-radius: var(--radius-md);
  padding: 12px 14px 12px 4px;
}
.fields label {
  display: grid;
  position: relative;
  margin-left: 16px;
  min-width: 35px;
  max-width: calc(100% - 16px);
  font: 400 18px/24px var(--font-serif);
}
.fields label.joined {
  margin-left: 8px;
}
.joined::before {
  content: '-';
  position: absolute;
  left: -7px;
  top: 5px;
  color: var(--ink-muted);
}
.fields span,
.fields input {
  grid-area: 1 / 1;
  padding: 5px 7px;
  border: 1px solid transparent;
}
.fields span {
  visibility: hidden;
  white-space: pre;
  overflow: hidden;
}
.fields input {
  font: inherit;
  width: 100%;
  min-width: 0;
  text-align: center;
  background: var(--surface);
  border-color: var(--rule);
  border-radius: var(--radius-sm);
  outline: none;
  user-select: text;
}
.fields .active input {
  color: var(--rubric);
  border-color: var(--rubric);
  font-style: italic;
}
.fields .active span {
  font-style: italic;
}
.fields input:focus {
  box-shadow: 0 0 0 3px var(--rubric-wash);
}
.join {
  width: fit-content;
  margin: 6px 0;
  color: var(--ink-soft);
}
.join input {
  margin: 0;
}
.join:has(:disabled) {
  opacity: 0.55;
}
.sc-textarea {
  display: block;
  width: 100%;
  margin: 8px 0;
}
.hint {
  margin: 0 auto 0 0;
  align-self: center;
}
</style>
