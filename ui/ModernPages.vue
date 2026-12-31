<script setup lang="ts">
// A peça na pauta moderna, só para ver, imprimir e salvar em PDF.
import { invoke } from '@tauri-apps/api/core'
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'
import type { Engraving } from './engraving'
import { paperWidth } from './layout'
import type { Score } from './model'
import type { ModernOptions } from './modern'
import { saveExport } from './provenance'

const props = defineProps<{
  score: Score
  piece: number
  name: string
  engraving: Engraving
  options: ModernOptions
  zoom: number
  selected: number
  maestro?: boolean
  maestroOutput?: boolean
}>()
const emit = defineEmits<{
  select: [index: number]
  error: [message: string]
  saved: [file: string]
}>()
const pages = ref<string[]>([])
const root = ref<HTMLElement>()
const printing = ref(false)
const printed = ref<string[]>([])

let generation = 0
async function draw() {
  const mine = ++generation
  try {
    const { piece, options, engraving } = props
    const drawn = await invoke<string[]>('modern_score', { piece, options, engraving, ...(props.maestro && {includeMaestro: true}) })
    if (mine !== generation) return
    pages.value = drawn
    await nextTick()
    mark()
  } catch (e) {
    if (mine === generation) emit('error', 'Não foi possível desenhar a partitura moderna: ' + e)
  }
}
/** A mesma nota fica marcada nas duas notações, também durante a reprodução. */
function mark() {
  root.value?.querySelector('.selected')?.classList.remove('selected')
  const note = root.value?.querySelector(`[data-note="${props.selected}"]`)
  note?.classList.add('selected')
  note?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' })
}
watch([() => props.score, () => props.piece, () => props.options, () => props.engraving, () => props.maestro], draw, {
  immediate: true,
})
watch(() => props.selected, mark, { flush: 'post' })
onBeforeUnmount(() => generation++)

/** Um clique escolhe a nota mais próxima. Um arrasto só move a folha. */
function press(start: PointerEvent) {
  if (start.button !== 0) return
  // A ferramenta Mão captura o ponteiro, então o clique não chega a esta folha.
  const release = (event: PointerEvent) => {
    window.removeEventListener('pointercancel', cancel)
    if (Math.hypot(event.clientX - start.clientX, event.clientY - start.clientY) <= 4) choose(event)
  }
  const cancel = () => window.removeEventListener('pointerup', release)
  window.addEventListener('pointerup', release, { once: true })
  window.addEventListener('pointercancel', cancel, { once: true })
}
function choose(event: PointerEvent) {
  let best = 14
  let found: number | undefined
  for (const note of root.value?.querySelectorAll('[data-note]') ?? []) {
    const box = note.getBoundingClientRect()
    const dx = Math.max(box.left - event.clientX, 0, event.clientX - box.right)
    const dy = Math.max(box.top - event.clientY, 0, event.clientY - box.bottom)
    const distance = Math.hypot(dx, dy)
    if (distance < best) {
      best = distance
      found = Number((note as SVGElement).dataset.note)
    }
  }
  if (found !== undefined) emit('select', found)
}

async function outputPages() {
  if (!!props.maestro === !!props.maestroOutput) return pages.value
  return invoke<string[]>('modern_score', {piece:props.piece, options:props.options, engraving:props.engraving,
    ...(props.maestroOutput && {includeMaestro:true})})
}
async function print() {
  try {
    printed.value = await outputPages()
    printing.value = true
    await nextTick()
    await document.fonts.ready
    window.print()
  } catch (e) {
    emit('error', String(e))
  } finally { printing.value = false }
}
async function pdf() {
  try {
    const { vectorPdf, drawing } = await import('./vectorPdf')
    const { base64 } = await import('./export')
    const sheets = !!props.maestro === !!props.maestroOutput
      ? Array.from(root.value!.querySelectorAll('svg'), drawing)
      : (await outputPages()).map(svg=>drawing(new DOMParser().parseFromString(svg,'image/svg+xml').documentElement))
    const file = await saveExport(
      props.name + ' (moderna)',
      'pdf',
      await base64(await vectorPdf(sheets, 210, 297, '')),
      [{ title: props.score.title, index: props.piece }],
    )
    if (file) emit('saved', file)
  } catch (e) {
    emit('error', e instanceof Error ? e.message : String(e))
  }
}
defineExpose({ print, pdf })
</script>
<template>
  <div
    ref="root"
    class="modern-pages"
    :style="{ width: (paperWidth * zoom) / 100 + 'px' }"
    @pointerdown="press"
  >
    <div v-for="(page, i) in pages" :key="i" class="modern-page" v-html="page" />
  </div>
  <!-- As regras de impressão de PrintPreview.vue mostram só este bloco no papel. -->
  <Teleport to="#app">
    <div
      v-if="printing"
      class="print-preview modern-print"
      style="--paper-width: 210mm; --paper-height: 297mm"
    >
      <component :is="'style'">@page {size: 210mm 297mm; margin: 0}</component>
      <div class="paper-stack">
        <div v-for="(page, i) in printed" :key="i" class="paper" v-html="page" />
      </div>
    </div>
  </Teleport>
</template>
<style scoped>
.modern-pages {
  margin: 0 auto;
  user-select: none;
}
.modern-page {
  background: white;
  color: black;
  box-shadow: var(--elev-3);
  margin-bottom: 20px;
}
.modern-page :deep(svg),
.modern-print :deep(svg) {
  display: block;
  width: 100%;
  height: auto;
}
.modern-page :deep(.selected) {
  fill: var(--rubric);
}
@media screen {
  .modern-print {
    display: none;
  }
}
</style>
