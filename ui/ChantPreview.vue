<script setup lang="ts">
import { t as translate } from './i18n'
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Clean } from './clean'

const props = defineProps<{ id: number; clean: Clean }>()
const box = ref<HTMLElement>()
const svg = ref('')
const systems = ref(0)
const failed = ref(false)
let observer: IntersectionObserver | undefined

let visible = false
let generation = 0
async function load() {
  const mine = ++generation
  visible = true
  failed.value = false
  try {
    const [image, count] = await invoke<[string, number]>('gregobase_preview', { id: props.id, clean: props.clean })
    if (mine !== generation) return
    svg.value = image
    systems.value = count
  } catch {
    if (mine === generation) failed.value = true
  }
}
watch(
  () => props.clean,
  () => visible && void load(),
)
// Uma busca traz até cem cantos. Desenhe só os que chegam perto da tela.
onMounted(() => {
  observer = new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return
      observer?.disconnect()
      void load()
    },
    { rootMargin: '200px' },
  )
  observer.observe(box.value!)
})
onBeforeUnmount(() => observer?.disconnect())
</script>

<template>
  <span v-if="failed" class="sc-list__date">{{ translate('Prévia indisponível') }}</span>
  <!-- O SVG vem do renderizador do Notker, que escapa os textos do canto. -->
  <span v-if="systems && !failed" class="sc-list__date">
    {{ systems === 1 ? translate('Só uma pauta') : systems + ' ' + translate('pautas') }}
  </span>
  <span v-show="!failed" ref="box" class="preview" aria-hidden="true" v-html="svg"></span>
</template>

<style scoped>
/* A folha é branca nos dois temas, como na pauta do editor. */
.preview {
  display: block;
  width: min(520px, 100%);
  min-height: 64px;
  margin: 6px 0 4px;
  border-radius: var(--radius-sm);
  background: white;
  box-shadow: 0 0 0 1px var(--rule-soft);
  pointer-events: none;
}
.preview :deep(svg) {
  display: block;
  width: 100%;
  height: auto;
  font-kerning: none;
  font-variant-ligatures: none;
}
</style>
