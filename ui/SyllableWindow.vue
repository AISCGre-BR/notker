<script setup lang="ts">
// Uma sílaba "travada": a pauta mostra só ela, com as ferramentas da janela principal.
// O App move o painel, os botões e a faixa de contexto para os espaços marcados com id.
import { computed, ref } from 'vue'
import { Redo2, Undo2 } from '@lucide/vue'
import Sheet from './Sheet.vue'
import type { EraseTarget } from './eraser'
import type { Engraving } from './engraving'
import type { PreviewStep } from './useNoteDrag'
import type { NabcTool } from './nabc'
import type { NabcInsertion } from './nabcInsertion'
import {
  plainText,
  type Action,
  type ContextTarget,
  type Insertion,
  type MusicSymbol,
  type Operation,
  type Range,
  type Score,
  type Tool,
} from './model'

type Bar = { group: number; ordinal: number; symbol: MusicSymbol }
const props = defineProps<{
  score: Score
  group: number
  engraving: Engraving
  selected: number
  selectedBar?: MusicSymbol
  range?: Range
  anchor?: number
  highlight?: Range
  tool?: Tool
  nabcTool?: NabcTool
  erasing: boolean
  paletteDrag?: Action
  editingLyric: boolean
  busy: boolean
  canUndo: boolean
  canRedo: boolean
  playing: boolean
  hint: string
  notice: string
  failed: boolean
  previewStep?: PreviewStep
}>()
const zoom = defineModel<number>('zoom', { required: true })
const emit = defineEmits<{
  insert: [slot: Insertion]
  insertNabc: [op: NabcInsertion, index?: number]
  nabc: [op: Operation]
  bar: [bar: Bar]
  context: [target: ContextTarget]
  lyric: [group: number]
  comment: [group: number]
  above: [group: number, note?: number]
  translation: []
  span: [first: number, last: number]
  dropAction: [index: number, action: Action]
  hover: [slot?: Insertion]
  hint: [text: string]
  error: [message: string]
  cancel: []
  dismiss: []
  erase: [target: EraseTarget]
  select: [index: number]
  shift: [index: number, delta: number]
  history: [redo: boolean]
  play: []
  close: []
}>()
const sheet = ref<InstanceType<typeof Sheet>>()
const current = computed(() => props.score.groups[props.group])
const notes = computed(() => current.value.symbols.filter((s) => s.kind === 'note'))
// A clave anterior entra no recorte só para situar a leitura.
const borrowed = computed(() =>
  current.value.symbols[0]?.kind === 'clef'
    ? undefined
    : props.score.groups
        .slice(0, props.group)
        .flatMap((g) => g.symbols)
        .filter((s) => s.kind === 'clef')
        .at(-1),
)
const single = computed<Score>(() => {
  const group = current.value
  const symbols = borrowed.value ? [borrowed.value, ...group.symbols] : group.symbols
  return { ...props.score, title: '', comments: [], groups: [{ ...group, symbols }] }
})
const look = computed<Engraving>(() => ({
  ...props.engraving,
  initialLines: '0',
  mode: 'hidden',
  margin: 50,
  title: false,
}))
// No recorte, a sílaba é o grupo 0 e a clave emprestada ocupa o primeiro sinal.
function ordinal(value: number) {
  return borrowed.value ? value - 1 : value
}
function bar(target: Bar) {
  const at = ordinal(target.ordinal)
  if (at >= 0) emit('bar', { ...target, group: props.group, ordinal: at })
}
function context(target: ContextTarget) {
  const at = target.ordinal === undefined ? undefined : ordinal(target.ordinal)
  if (at === undefined || at >= 0) emit('context', { ...target, group: props.group, ordinal: at })
}
function erase(target: EraseTarget) {
  if (!('group' in target)) return emit('erase', target)
  if (target.kind !== 'control') return emit('erase', { ...target, group: props.group })
  const at = ordinal(target.ordinal)
  if (at >= 0) emit('erase', { ...target, group: props.group, ordinal: at })
}
function insert(slot: Insertion) {
  if (!props.busy) emit('insert', { ...slot, group: props.group })
}
function change(op: Operation) {
  emit('nabc', 'group' in op ? { ...op, group: props.group } : op)
}
const preview = computed<PreviewStep | undefined>(() => {
  const step = props.previewStep
  return step && ((_group, index, delta) => step(props.group, index, delta))
})
defineExpose({ lyricPoint: () => sheet.value?.lyricPoint(0) })
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')">
    <section class="sc-dialog" role="dialog" aria-modal="true" aria-label="Sílaba">
      <div class="tools">
        <h2 class="sc-dialog__title">{{ plainText(current.lyric) || '∅' }}</h2>
        <span class="sc-muted">{{ notes.length }} nota(s)</span>
        <button
          class="sc-btn sc-btn--icon"
          aria-label="Desfazer"
          title="Desfazer (Ctrl+Z)"
          :disabled="!canUndo"
          @click="emit('history', false)"
        >
          <Undo2 />
        </button>
        <button
          class="sc-btn sc-btn--icon"
          aria-label="Refazer"
          title="Refazer (Ctrl+Shift+Z)"
          :disabled="!canRedo"
          @click="emit('history', true)"
        >
          <Redo2 />
        </button>
        <div id="syllable-actions" class="slot"></div>
        <button
          class="sc-btn"
          title="Ouvir a sílaba (Espaço)"
          :disabled="!notes.length"
          @click="emit('play')"
        >
          {{ playing ? 'Pausar' : 'Ouvir' }}
        </button>
        <input v-model.number="zoom" type="range" min="100" max="500" aria-label="Zoom da sílaba" />
        <button class="sc-btn sc-btn--filled" @click="emit('close')">Concluir</button>
      </div>
      <div class="body">
        <div id="syllable-panel" class="slot"></div>
        <div class="stage">
          <div id="syllable-strip"></div>
          <div class="paper sc-workspace">
            <Sheet
              ref="sheet"
              :score="single"
              :inspect="false"
              :engraving="look"
              :selected="selectedBar ? -1 : selected"
              :selected-bar="selectedBar"
              :range="range"
              :anchor="anchor"
              :highlight="highlight"
              :zoom="zoom"
              :tool="tool"
              :nabc-tool="nabcTool"
              :erasing="erasing"
              :palette-drag="paletteDrag"
              :inline="editingLyric ? 0 : undefined"
              :preview-step="preview"
              @insert="insert"
              @insert-nabc="(op, index) => emit('insertNabc', { ...op, group }, index)"
              @nabc="change"
              @bar="bar"
              @context="context"
              @lyric="emit('lyric', group)"
              @comment="emit('comment', group)"
              @above="(_group, note) => emit('above', group, note)"
              @translation="emit('translation')"
              @span="(first, last) => emit('span', first, last)"
              @drop-action="(index, action) => emit('dropAction', index, action)"
              @hover="emit('hover', $event && { ...$event, group })"
              @hint="emit('hint', $event)"
              @error="emit('error', $event)"
              @cancel="emit('cancel')"
              @erase="erase"
              @select="emit('select', $event)"
              @shift="(i, d) => emit('shift', i, d)"
            />
          </div>
          <p v-if="failed" class="status alert" role="alert">
            {{ notice }}
            <button class="sc-btn" @click="emit('dismiss')">Fechar aviso</button>
          </p>
          <p v-else class="status" role="status">{{ notice || hint }}</p>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overlay {
  z-index: 10;
}
.sc-dialog {
  width: 94vw;
  height: calc(100vh - 80px);
}
.tools {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.tools h2 {
  font-family: var(--font-serif);
}
.tools > input {
  margin-left: auto;
}
.slot {
  display: flex;
  min-height: 0;
}
.body {
  display: flex;
  flex: 1;
  gap: 12px;
  min-height: 0;
}
.body :deep(aside) {
  margin: 0;
}
.stage {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
}
.paper {
  flex: 1;
  overflow: auto;
  padding: 12px;
  border-radius: var(--radius-lg);
}
.status {
  min-height: 16px;
  margin: 6px 0 0;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}
.status.alert {
  color: var(--danger);
}
</style>
