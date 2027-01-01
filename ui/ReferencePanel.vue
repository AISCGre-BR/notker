<script setup lang="ts">
import { t as translate } from './i18n'
// Um PDF ou uma imagem ao lado da pauta, para copiar o canto.
import { X } from '@lucide/vue'
import { nextTick, onBeforeUnmount, ref, shallowRef, watch } from 'vue'
import type { PDFDocumentProxy } from 'pdfjs-dist'
import { useTrackpad, viewGesture, zoomCentre } from './viewTools'
import { pickReference, drawPage, imageUrl, loadPdf, type ReferenceSource } from './reference'

const props = defineProps<{ source?: ReferenceSource }>()
const review = shallowRef<ReferenceSource['review']>()
const showOmr = ref(false)
const emit = defineEmits<{ close: [] }>()
const name = ref('')
const image = ref('')
const pdf = shallowRef<PDFDocumentProxy>()
const pages = ref(0)
const zoom = ref(100)
const error = ref('')
const canvases = ref<HTMLCanvasElement[]>([])
const content = ref<HTMLElement>()
let generation = 0
let observer: IntersectionObserver | undefined

const setZoom = (value: number) => (zoom.value = Math.max(50, Math.min(400, value)))
// Os mesmos gestos da partitura: a pinça e Ctrl + roda ampliam sob o ponteiro.
const trackpad = useTrackpad(() => ({ el: content.value, limits: [50, 400], zoom: () => zoom.value, set: setZoom }))

function close() {
  trackpad.finish()
  generation++
  observer?.disconnect()
  void pdf.value?.loadingTask.destroy()
  pdf.value = undefined
  pages.value = 0
  image.value = ''
  name.value = ''
  error.value = ''
  review.value = undefined
  showOmr.value = false
}
async function pick() {
  const before = generation
  try {
    const source = await pickReference()
    if (source && before === generation) await open(source)
  } catch (reason) {
    if (before === generation) error.value = translate(String(reason))
  }
}
async function open(source?: ReferenceSource) {
  close()
  if (!source) return
  const mine = generation
  const { file } = source
  name.value = file.name
  review.value = source.review
  zoom.value = 100
  content.value?.scrollTo(0, 0)
  try {
    if (file.type === 'application/pdf' || /\.pdf$/i.test(file.name)) {
      const loaded = await loadPdf(file)
      if (mine !== generation) return void loaded.loadingTask.destroy()
      pdf.value = loaded
      pages.value = loaded.numPages
      await nextTick()
      if (mine === generation) observePages(loaded, mine)
    } else {
      const url = await imageUrl(file)
      if (mine === generation) image.value = url
    }
  } catch (e) {
    if (mine === generation) error.value = translate('Não foi possível abrir o arquivo: ') + String(e)
  }
}

// Em livros grandes, só as páginas próximas da área visível mantêm os pixels na memória.
function observePages(document: PDFDocumentProxy, mine: number) {
  const visible = new Set<HTMLCanvasElement>()
  const rendering = new Set<HTMLCanvasElement>()
  function release(canvas: HTMLCanvasElement) {
    canvas.style.aspectRatio = canvas.width + ' / ' + canvas.height
    canvas.width = canvas.height = 0
  }
  observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const canvas = entry.target as HTMLCanvasElement
        if (!entry.isIntersecting) {
          if (visible.delete(canvas) && !rendering.has(canvas)) release(canvas)
          continue
        }
        visible.add(canvas)
        if (rendering.has(canvas)) continue
        rendering.add(canvas)
        drawPage(document, Number(canvas.dataset.page), canvas)
          .then(() => {
            canvas.style.aspectRatio = 'auto'
            if (!visible.has(canvas)) release(canvas)
          })
          .catch((e) => {
            if (mine === generation)
              error.value = translate('Erro na página ') + canvas.dataset.page + ': ' + e
          })
          .finally(() => rendering.delete(canvas))
      }
    },
    { root: content.value, rootMargin: '500px' },
  )
  for (const canvas of canvases.value) observer.observe(canvas)
}
watch(() => props.source, open, { immediate: true })
onBeforeUnmount(close)
</script>

<template>
  <div class="reference sc-panel">
    <div class="sc-panel__head">
      <button class="pick sc-btn sc-btn--elevated" @click="pick">
        {{ translate('Abrir PDF ou imagem') }}
      </button>
      <span class="sc-serif" :title="name">{{ name }}</span>
      <input
        :value="Math.round(zoom)"
        type="range"
        min="50"
        max="400"
        :aria-label="translate('Zoom da referência')"
        :title="translate('Zoom · também com Ctrl + roda do mouse ou pinça')"
        @input="
          trackpad.finish();
          zoomCentre(content, () => setZoom(Number(($event.target as HTMLInputElement).value)))
        "
      />
      <button
        class="sc-btn sc-btn--icon"
        :aria-label="translate('Fechar referência')"
        :title="translate('Fechar referência')"
        @click="emit('close')"
      >
        <X />
      </button>
    </div>
    <div v-if="review" class="review">
      <p role="status">
        <strong>OMR · Beta</strong>
        <template v-if="review.read === 0">
          {{ translate('Nenhuma pauta reconhecida. Copie o canto usando o original abaixo.') }}
        </template>
        <template v-else>
          <span v-if="review.total > 1">{{ review.read }} de {{ review.total }} {{ translate('páginas lidas.') }}</span>
          {{ translate('Confira as claves, as notas e a letra antes de salvar.') }}
        </template>
      </p>
      <label v-if="review.read" class="show-omr">
        <input v-model="showOmr" type="checkbox" />
        {{ translate('Mostrar leitura do OMR em vermelho') }}
      </label>
      <details v-if="review.warnings.length">
        <summary>{{ translate('Avisos da leitura (') }}{{ review.warnings.length }})</summary>
        <ul>
          <li v-for="(message, i) in review.warnings" :key="i">{{ message }}</li>
        </ul>
      </details>
    </div>
    <!-- Sempre a ferramenta Mão: aqui não há o que selecionar nem editar. -->
    <div
      ref="content"
      class="content"
      :class="{ hand: image || pages }"
      @pointerdown="(image || pages) && viewGesture($event, content, 'hand', zoom, setZoom)"
    >
      <p v-if="error" class="alert" role="alert">{{ error }}</p>
      <p class="sc-empty" v-else-if="!image && !pages">{{ translate('Escolha o arquivo que você quer copiar.') }}</p>
      <div v-show="image || pages" class="reference-pages" :style="{ width: zoom + '%' }">
        <div v-for="i in image ? 1 : pages" :key="name + i" class="page">
          <img
            v-if="image"
            :src="image"
            :alt="name"
            draggable="false"
            @error="error = translate('Não foi possível exibir a imagem.')"
          />
          <canvas v-else ref="canvases" :data-page="i" />
          <img
            v-if="showOmr && review?.overlays[i]"
            class="prediction"
            :src="review.overlays[i]"
            :alt="translate('Leitura original do OMR')"
            loading="lazy"
            draggable="false"
          />
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.reference {
  flex: 0 0 42%;
  min-width: 0;
  margin: 12px 12px 12px 0;
  display: flex;
  flex-direction: column;
}
.sc-panel__head {
  flex: none;
  padding-left: 8px;
}
.sc-panel__head input[type='range'] {
  min-width: 40px;
  max-width: 26%;
}
.sc-panel__head > span {
  flex: 1;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.pick:focus-within {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
.review {
  padding: 8px 12px;
  background: var(--rubric-wash);
  border-top: 1px solid var(--rule-soft);
  font-size: 13px;
  overflow: auto;
  max-height: 30%;
}
.review p {
  margin: 0;
}
.review strong {
  color: var(--rubric);
  margin-right: 6px;
  white-space: nowrap;
}
.show-omr {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 5px;
  cursor: pointer;
  color: var(--rubric);
  accent-color: var(--rubric);
}
.review summary {
  cursor: pointer;
  margin-top: 4px;
}
.review ul {
  padding-left: 18px;
  margin: 4px 0;
}
canvas {
  aspect-ratio: 210 / 297;
}
.content {
  flex: 1;
  overflow: auto;
  padding: 10px;
  border-top: 1px solid var(--rule-soft);
}
.reference-pages {
  margin: 0 auto;
  user-select: none;
}
.page {
  position: relative;
  margin-bottom: 10px;
  background: white;
}
.prediction {
  position: absolute;
  inset: 0;
  height: 100%;
  pointer-events: none;
}
img,
canvas {
  display: block;
  width: 100%;
}
</style>
