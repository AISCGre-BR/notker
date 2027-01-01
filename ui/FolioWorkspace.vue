<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import GabcEditor from './GabcEditor.vue'
import ImagePreview from './ImagePreview.vue'
import { chantName } from './folioCompose'
import type { Score } from './model'
import SplitHandle from './SplitHandle.vue'
import { t } from './i18n'
import { drawPage, loadPdf } from './reference'
import type { FolioFiles } from './useFolio'

const props = defineProps<{ files: FolioFiles; view: number; scores: Score[]; image?: string }>()
const emit = defineEmits<{ closeImage: [] }>()
const files = reactive(props.files)
const pages = ref(0)
const canvases = ref<HTMLCanvasElement[]>([])
const editor = ref<InstanceType<typeof GabcEditor>>()
const imageTag = (name: string) => `<img src="${name}" alt="">`
const insertChant = (piece: number) => editor.value?.insert(files.directive(piece))
const insertImage = (name: string) => editor.value?.insert(imageTag(name))
defineExpose({ insertChant, insertImage })
/** Menu "Inserir": o valor escolhido diz o que entra no lugar do cursor. */
function pick(event: Event) {
  const menu = event.target as HTMLSelectElement
  const [kind, value] = [menu.value.slice(0, 1), menu.value.slice(2)]
  menu.value = ''
  if (kind === 'c') insertChant(Number(value))
  else if (kind === 'i') insertImage(value)
  else if (kind === 'p') editor.value?.insert('<div class="nova-pagina"></div>')
}

let timer: ReturnType<typeof setTimeout>
/** A prévia se atualiza quando a digitação para. */
function schedule(delay = 1200) {
  clearTimeout(timer)
  if (props.view === 2) return
  timer = setTimeout(async () => {
    if (files.composing) return schedule()
    if (files.outdated) await files.compose()
  }, delay)
}
watch([() => files.source, () => props.view], () => schedule())
// A prévia volta com telas novas depois de a imagem fechar.
watch(() => props.image, (shown) => !shown && void draw(), { flush: 'post' })
onMounted(() => (files.pdf ? void draw() : schedule(100)))
onBeforeUnmount(() => clearTimeout(timer))

let generation = 0
async function draw() {
  const current = ++generation
  const bytes = files.pdf?.bytes
  if (!bytes || props.view === 2) return
  const document = await loadPdf(new File([bytes], 'folheto.pdf', { type: bytes.type }))
  try {
    if (current !== generation) return
    pages.value = document.numPages
    await nextTick()
    for (let page = 1; page <= document.numPages && current === generation; page++)
      await drawPage(document, page, canvases.value[page - 1])
  } finally {
    await document.loadingTask.destroy()
  }
}
watch([() => files.pdf, () => props.view], draw, { flush: 'post' })

function keys(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
    event.preventDefault()
    event.stopPropagation()
    void files.flush().then(() => files.compose())
  }
}
</script>

<template>
  <!-- Sair do editor grava já, antes de fechar a janela ou acionar um menu. -->
  <div class="folio" @keydown="keys" @focusout="files.flush()">
    <ImagePreview v-if="image" :name="image" :src="files.assets[image]" @close="emit('closeImage')" />
    <section v-else-if="view !== 2" class="preview sc-panel" :aria-label="t('Prévia do folheto')">
      <div class="sc-panel__head">
        <h2 class="sc-panel__title">{{ t('Prévia do folheto') }} <small>({{ t('Experimental') }})</small></h2>
        <label>{{ t('Papel') }}
          <select :value="files.draft?.paper"
            @change="files.change({ paper: ($event.target as HTMLSelectElement).value as 'A4' | 'A5' })">
            <option>A4</option><option>A5</option>
          </select>
        </label>
        <label>{{ t('Margem (mm)') }}
          <input type="number" min="5" max="30" :value="files.draft?.margin"
            @change="files.change({ margin: Math.min(30, Math.max(5, Math.round(Number(($event.target as HTMLInputElement).value) || 14))) })" />
        </label>
        <button v-if="files.viaDialog" class="sc-btn sc-btn--filled" :disabled="!files.page || files.outdated" @click="files.printDialog()">
          {{ t('Imprimir / salvar PDF') }}
        </button>
        <label v-if="!files.viaDialog"><input v-model="files.includeSource" type="checkbox" /> {{ t('Incluir GABC') }}</label>
        <button v-if="!files.viaDialog" class="sc-btn sc-btn--filled" :disabled="!files.pdf || files.outdated" @click="files.exportPdf()">
          {{ t('Exportar PDF') }}
        </button>
      </div>
      <p v-if="files.error" class="error" role="alert">{{ files.error }}</p>
      <p v-else role="status">
        {{ files.composing ? t('Aguarde…') : files.outdated ? t('A prévia está desatualizada.') : files.status }}
      </p>
      <template v-if="files.viaDialog">
        <p>{{ t('A paginação aparece no diálogo de impressão.') }}</p>
        <iframe v-if="files.page" :src="files.page.url" sandbox="" :title="t('Prévia do folheto')" />
      </template>
      <div v-else class="pages">
        <canvas v-for="page in pages" :key="page" ref="canvases" />
      </div>
    </section>
    <div v-if="view === 2 && files.error" class="error floating" role="alert">{{ files.error }}</div>
    <SplitHandle v-if="view === 1" />
    <GabcEditor
      v-if="files.draft && files.file"
      v-show="view !== 2 || !image"
      ref="editor"
      :key="files.file"
      :class="{ split: view !== 2 }"
      :file="files.file"
      :text="files.file === 'style.css' ? files.draft.css : files.draft.html"
      :groups="[]"
      :selected="-1"
      ready
      :pending="false"
      :applying="false"
      :busy="false"
      error=""
      :converted="false"
      @input="files.change(files.file === 'style.css' ? { css: $event } : { html: $event })"
    >
      <template v-if="files.file === 'index.html'" #actions>
        <select class="sc-select" :aria-label="t('Inserir no folheto')" @change="pick">
          <option value="">{{ t('Inserir…') }}</option>
          <optgroup :label="t('Cantos')">
            <option v-for="(score, i) in scores" :key="i" :value="'c:' + i">
              {{ chantName(score) || t('Sem título') }}
            </option>
          </optgroup>
          <optgroup v-if="Object.keys(files.assets).length" :label="t('Imagens')">
            <option v-for="name in Object.keys(files.assets)" :key="name" :value="'i:' + name">{{ name }}</option>
          </optgroup>
          <option value="p:">{{ t('Quebra de página') }}</option>
        </select>
      </template>
    </GabcEditor>
  </div>
</template>

<style scoped>
.folio { display: flex; flex: 1; min-width: 0; min-height: 0; position: relative; }
.preview { flex: 1; display: flex; flex-direction: column; margin: 12px; min-width: 0; min-height: 0; }
.sc-panel__head { flex: none; flex-wrap: wrap; gap: 10px; font-size: 13px; }
.sc-panel__head h2 { margin-right: auto; }
input[type='number'] { width: 4.5em; }
p { margin: 0; padding: 4px 14px; font-size: 12px; min-height: 1.6em; }
.error { color: var(--danger); }
iframe { flex: 1; min-height: 0; border: 0; background: #fff; }
.floating { position: absolute; bottom: 60px; left: 26px; right: 26px; z-index: 1; font-size: 12px; }
.pages { flex: 1; overflow: auto; display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 12px; }
canvas { width: 100%; max-width: 640px; flex-shrink: 0; background: white; box-shadow: 0 1px 6px #0003; }
.folio :deep(.code.split) { flex: 0 0 var(--code-width, 45%); }
</style>
