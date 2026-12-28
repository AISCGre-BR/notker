<script setup lang="ts">
// Um PDF ou uma imagem ao lado da pauta, para copiar o canto.
import { X } from '@lucide/vue'
import { nextTick, onBeforeUnmount, ref, shallowRef } from 'vue'
import type { PDFDocumentProxy } from 'pdfjs-dist'
import { useTrackpad, viewGesture, zoomCentre } from './viewTools'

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

const setZoom = (value: number) => (zoom.value = Math.max(50, Math.min(400, value)))
// Os mesmos gestos da partitura: a pinça e Ctrl + roda ampliam sob o ponteiro.
useTrackpad(() => ({ el: content.value, zoom: () => zoom.value, set: setZoom }))

async function close() {
  generation++
  const old = pdf.value
  pdf.value = undefined
  pages.value = 0
  image.value = ''
  await old?.loadingTask.destroy()
}
async function open(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  await close()
  const mine = generation
  name.value = file.name
  error.value = ''
  zoom.value = 100
  try {
    if (file.type === 'application/pdf' || /\.pdf$/i.test(file.name)) {
      const lib = await import('pdfjs-dist/legacy/build/pdf.mjs')
      const worker = await import('pdfjs-dist/legacy/build/pdf.worker.min.mjs?url')
      lib.GlobalWorkerOptions.workerSrc = worker.default
      const loaded = await lib.getDocument({ data: await file.arrayBuffer() }).promise
      if (mine !== generation) return void loaded.loadingTask.destroy()
      pdf.value = loaded
      pages.value = loaded.numPages
      await nextTick()
      await draw(mine)
    } else {
      // A política de segurança aceita imagens em data:, não em blob:.
      const reader = new FileReader()
      reader.onload = () => mine === generation && (image.value = String(reader.result))
      reader.readAsDataURL(file)
    }
  } catch (e) {
    error.value = 'Não foi possível abrir o arquivo: ' + String(e)
  }
}
async function draw(mine: number) {
  for (let i = 1; i <= pages.value && mine === generation && pdf.value; i++) {
    const page = await pdf.value.getPage(i)
    const viewport = page.getViewport({ scale: 2 })
    const canvas = canvases.value[i - 1]
    canvas.width = viewport.width
    canvas.height = viewport.height
    await page.render({ canvas, viewport }).promise
  }
}
onBeforeUnmount(close)
</script>

<template>
  <div class="reference sc-panel">
    <div class="sc-panel__head">
      <label class="pick sc-btn sc-btn--elevated">
        Abrir PDF ou imagem
        <input type="file" accept=".pdf,image/*" @change="open" />
      </label>
      <span class="sc-serif" :title="name">{{ name }}</span>
      <input
        :value="Math.round(zoom)"
        type="range"
        min="50"
        max="400"
        aria-label="Zoom da referência"
        title="Zoom · também com Ctrl + roda do mouse ou pinça"
        @input="
          zoomCentre(content, () => setZoom(Number(($event.target as HTMLInputElement).value)))
        "
      />
      <button
        class="sc-btn sc-btn--icon"
        aria-label="Fechar referência"
        title="Fechar referência"
        @click="emit('close')"
      >
        <X />
      </button>
    </div>
    <!-- Sempre a ferramenta Mão: aqui não há o que selecionar nem editar. -->
    <div
      ref="content"
      class="content"
      :class="{ hand: image || pages }"
      @pointerdown="(image || pages) && viewGesture($event, content, 'hand', zoom, setZoom)"
    >
      <p v-if="error" class="alert" role="alert">{{ error }}</p>
      <p class="sc-empty" v-else-if="!image && !pages">Escolha o arquivo que você quer copiar.</p>
      <div v-show="image || pages" class="reference-pages" :style="{ width: zoom + '%' }">
        <img v-if="image" :src="image" :alt="name" draggable="false" />
        <canvas v-for="i in pages" :key="name + i" ref="canvases" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.reference {
  flex: 0 0 42%;
  margin: 12px 12px 12px 0;
  display: flex;
  flex-direction: column;
}
.sc-panel__head {
  flex: none;
  padding-left: 8px;
}
.sc-panel__head > span {
  flex: 1;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.pick input {
  position: absolute;
  opacity: 0;
  width: 1px;
}
.pick:focus-within {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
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
img,
canvas {
  display: block;
  width: 100%;
  margin-bottom: 10px;
  background: white;
}
</style>
