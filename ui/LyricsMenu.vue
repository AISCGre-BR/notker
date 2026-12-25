<script setup lang="ts">
import LyricToolbar from './LyricToolbar.vue'
import { computed, nextTick, onMounted, ref, shallowReactive } from 'vue'
import { Check, ChevronLeft, ChevronRight, ClipboardPaste, Type, X } from '@lucide/vue'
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
  <dialog ref="dialog" aria-labelledby="lyrics-heading" @cancel.prevent="cancel" @keydown="keydown">
    <div class="heading">
      <Type />
      <h2 id="lyrics-heading">Editar texto</h2>
      <button title="Fechar (Esc)" aria-label="Fechar" @click="cancel" :disabled="busy">
        <X />
      </button>
    </div>
    <div class="controls">
      <button
        title="Sílaba anterior (Ctrl + ←)"
        aria-label="Sílaba anterior"
        :disabled="!active || pasting || busy"
        @click="focus(active - 1)"
      >
        <ChevronLeft />
      </button>
      <span>Sílaba {{ active + 1 }} de {{ fields.length }}</span>
      <button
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
        class="paste"
        :disabled="busy || !fields[active].musical"
        @click="startPaste"
      >
        <ClipboardPaste :size="16" />Colar trecho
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
        ref="input"
        id="passage"
        v-model="pasted"
        rows="3"
        placeholder="A-ve ma-ris stel-la"
      />
      <p v-if="passage.error" class="error" role="alert">{{ passage.error }}</p>
      <p v-else>
        Use hífen entre sílabas, espaço entre palavras e _ para deixar um grupo sem letra.
      </p>
      <div class="actions">
        <button @click="cancelPaste">Voltar</button>
        <button
          class="primary"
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
      <p v-if="error" role="alert" class="error">{{ error }}</p>
      <div class="actions">
        <p>Hífen une sílabas · Espaço inicia palavra · Ctrl + ←/→ navega</p>
        <button @click="cancel" :disabled="busy">Cancelar</button>
        <button
          class="primary"
          title="Aplicar alterações (Ctrl+Enter)"
          @click="apply"
          :disabled="busy"
        >
          <Check :size="16" />Aplicar
        </button>
      </div>
    </template>
  </dialog>
</template>

<style scoped>
dialog {
  background: var(--panel);
  color: inherit;
  border: 1px solid #50545e;
  border-radius: 10px;
  box-shadow: 0 16px 64px #0006;
  width: min(720px, 92vw);
  max-height: 92vh;
  padding: 18px 22px;
}
dialog::backdrop {
  background: #0006;
}
.heading,
.controls,
.actions,
.join {
  display: flex;
  align-items: center;
  gap: 8px;
}
.heading > svg {
  color: var(--blue);
}
h2 {
  font-size: 17px;
  margin: 0 auto 0 0;
}
button {
  min-width: 32px;
  height: 32px;
}
.controls {
  margin: 12px 0 8px;
  color: #d4d8e1;
  font-size: 12px;
}
.pitches {
  color: var(--blue);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  flex: 1;
}
.paste {
  border: 1px solid #52565f;
  padding: 0 10px;
}
.fields {
  display: flex;
  flex-wrap: wrap;
  align-content: flex-start;
  row-gap: 10px;
  max-height: min(38vh, 340px);
  overflow: auto;
  border: 1px solid #43464d;
  background: #202227;
  border-radius: 6px;
  padding: 12px 14px 12px 4px;
}
.fields label {
  display: grid;
  position: relative;
  margin-left: 16px;
  min-width: 35px;
  max-width: calc(100% - 16px);
  font:
    19px 'Latin Modern Roman',
    serif;
}
.fields label.joined {
  margin-left: 8px;
}
.joined::before {
  content: '-';
  position: absolute;
  left: -7px;
  top: 5px;
  color: #aab0bb;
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
  background: #2c2f35;
  border-color: #40434b;
  border-radius: 4px;
  outline: none;
}
.fields .active input {
  background: #2c4567;
  border-color: var(--blue);
}
.fields input:focus {
  box-shadow: 0 0 0 1px var(--blue);
}
.join {
  width: fit-content;
  margin: 14px 0;
  color: #d4d8e1;
}
.join input {
  margin: 0;
  accent-color: var(--blue);
}
.join:has(:disabled) {
  opacity: 0.55;
}
.actions {
  justify-content: flex-end;
  margin-top: 16px;
}
.actions button {
  padding: 0 14px;
}
p {
  margin: 0 auto 0 0;
  font-size: 12px;
  color: #bfc3cc;
}
.primary {
  background: #79aaff;
  color: #142034;
  font-weight: 600;
}
.primary:hover:not(:disabled) {
  background: #9fc2ff;
}
.passage {
  margin-top: 14px;
}
textarea {
  display: block;
  width: 100%;
  padding: 8px;
  margin: 8px 0;
  background: #202227;
  color: inherit;
  font: inherit;
  border: 1px solid #545967;
  border-radius: 5px;
  resize: vertical;
}
textarea:focus {
  outline: 1px solid var(--blue);
}
.error {
  color: #ffa997;
}
</style>
