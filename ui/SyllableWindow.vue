<script setup lang="ts">
// Uma sílaba "travada": cada clique na pauta acrescenta uma nota só nela.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import Sheet from './Sheet.vue'
import type { Engraving } from './engraving'
import type { PreviewStep } from './useNoteDrag'
import { plainText, simpleShapes, type Insertion, type Score, type Tool } from './model'

const props = defineProps<{
  score: Score
  group: number
  engraving: Engraving
  selected: number
  busy: boolean
  previewStep: PreviewStep
}>()
const emit = defineEmits<{
  insert: [slot: Insertion]
  erase: [index: number]
  select: [index: number]
  shift: [index: number, delta: number]
  undo: []
  play: [first: number, last: number]
  close: []
}>()
const shape = ref<keyof typeof simpleShapes>('punctum')
const erasing = ref(false)
const zoom = ref(300)
const current = computed(() => props.score.groups[props.group])
const notes = computed(() => current.value?.symbols.filter((s) => s.kind === 'note') ?? [])
// A peça reduzida à sílaba, com a clave que vale nela.
const single = computed<Score>(() => {
  const group = current.value
  const clef = props.score.groups
    .slice(0, props.group)
    .flatMap((g) => g.symbols)
    .filter((s) => s.kind === 'clef')
    .at(-1)
  const symbols =
    clef && group.symbols[0]?.kind !== 'clef' ? [clef, ...group.symbols] : group.symbols
  return { ...props.score, title: '', comments: [], groups: [{ ...group, symbols }] }
})
const look = computed<Engraving>(() => ({
  ...props.engraving,
  initialLines: '0',
  mode: 'hidden',
  margin: 50,
  title: false,
}))
// No recorte, a sílaba é o grupo 0; devolva o índice real.
function insert(slot: Insertion) {
  if (!props.busy) emit('insert', { ...slot, group: props.group })
}
function preview(_group: number, index: number, delta: number) {
  return props.previewStep(props.group, index, delta)
}
function key(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
  else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') emit('undo')
  else return
  event.preventDefault()
}
onMounted(() => window.addEventListener('keydown', key))
onBeforeUnmount(() => window.removeEventListener('keydown', key))
</script>

<template>
  <div class="syllable-back" @pointerdown.self="emit('close')">
    <section role="dialog" aria-modal="true" aria-label="Sílaba">
      <header>
        <strong>Sílaba “{{ plainText(current.lyric) || '∅' }}”</strong>
        <span>{{ notes.length }} nota(s)</span>
        <select v-model="shape" aria-label="Forma da nota" @change="erasing = false">
          <option v-for="(label, id) in simpleShapes" :key="id" :value="id">{{ label }}</option>
        </select>
        <button :aria-pressed="erasing" @click="erasing = !erasing">Borracha</button>
        <button @click="emit('undo')">Desfazer</button>
        <button
          :disabled="!notes.length"
          @click="emit('play', notes[0].index, notes[notes.length - 1].index)"
        >
          Ouvir
        </button>
        <input v-model.number="zoom" type="range" min="100" max="500" aria-label="Zoom da sílaba" />
        <button @click="emit('close')">Concluir</button>
      </header>
      <p>
        {{
          erasing
            ? 'Clique em uma nota para apagar.'
            : 'Clique na pauta para acrescentar notas. A posição horizontal define a ordem.'
        }}
      </p>
      <div class="paper">
        <Sheet
          :score="single"
          :inspect="false"
          :engraving="look"
          :selected="selected"
          :zoom="zoom"
          :tool="erasing ? undefined : (shape as Tool)"
          :erasing="erasing"
          :preview-step="preview"
          @insert="insert"
          @erase="emit('erase', $event)"
          @select="emit('select', $event)"
          @shift="(i, d) => emit('shift', i, d)"
        />
      </div>
    </section>
  </div>
</template>

<style scoped>
.syllable-back {
  position: fixed;
  inset: 0;
  z-index: 10;
  display: grid;
  place-items: center;
  background: #0007;
}
section {
  width: 94vw;
  height: 80vh;
  display: flex;
  flex-direction: column;
  background: #292c32;
  color: #e3e6ee;
  border-radius: 10px;
  padding: 14px 18px;
}
header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}
button {
  padding: 4px 10px;
  background: #ffffff14;
}
button[aria-pressed='true'] {
  background: #354965;
}
.paper {
  flex: 1;
  overflow: auto;
}
</style>
