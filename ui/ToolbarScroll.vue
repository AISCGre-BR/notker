<script setup lang="ts">
import { ref, watchPostEffect } from 'vue'
import { ChevronLeft, ChevronRight } from '@lucide/vue'

defineProps<{ label: string; previous: string; next: string }>()
const frame = ref<HTMLElement>()
const viewport = ref<HTMLElement>()
const content = ref<HTMLElement>()
const overflow = ref(false)
const before = ref(false)
const after = ref(false)

function measure() {
  const area = viewport.value
  if (!area || !frame.value || !content.value) return
  // A largura externa não depende das setas. Evita mantê-las quando tudo já cabe.
  overflow.value = content.value.scrollWidth > frame.value.clientWidth
  before.value = area.scrollLeft > 1
  after.value = area.scrollLeft + area.clientWidth < area.scrollWidth - 1
}
watchPostEffect((cleanup) => {
  measure()
  if (!frame.value || !viewport.value || !content.value || typeof ResizeObserver === 'undefined') return
  const observer = new ResizeObserver(measure)
  for (const element of [frame.value, viewport.value, content.value]) observer.observe(element)
  cleanup(() => observer.disconnect())
})
function scroll(direction: number) {
  const area = viewport.value
  if (area) area.scrollBy({ left: direction * area.clientWidth * 0.8, behavior: 'auto' })
}
</script>

<template>
  <div ref="frame" class="scroll-frame">
    <button v-if="overflow" type="button" class="sc-btn sc-btn--icon" :disabled="!before"
      :title="previous" :aria-label="previous" @click="scroll(-1)"><ChevronLeft /></button>
    <div ref="viewport" class="viewport" role="group" :aria-label="label" @scroll="measure">
      <div ref="content" class="track" :class="{ scrollable: overflow }"><slot /></div>
    </div>
    <button v-if="overflow" type="button" class="sc-btn sc-btn--icon" :disabled="!after"
      :title="next" :aria-label="next" @click="scroll(1)"><ChevronRight /></button>
  </div>
</template>

<style scoped>
.scroll-frame { display: flex; align-items: center; min-width: 0; flex: 1; gap: 3px; }
.scroll-frame > button { flex: none; }
.scroll-frame > button:enabled { background: var(--surface); box-shadow: var(--piece-shadow); }
.viewport { min-width: 0; flex: 1; overflow-x: auto; scrollbar-width: thin; }
/* No WebKit a barra de rolagem pode se sobrepor às legendas dos grupos. */
.scrollable { padding-bottom: 8px; }
.track { display: flex; width: max-content; gap: var(--toolbar-gap, 0px); }
@media (prefers-reduced-motion: no-preference) { .viewport { scroll-behavior: smooth; } }
</style>
