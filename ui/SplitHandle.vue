<script setup lang="ts">
/** Divisória entre as colunas. À direita do centro, define `--code-width` (o
 * que quer que ocupe a direita); à esquerda, `--side-width` no `main`. */
import { onMounted, ref } from 'vue'
import { t } from './i18n'

const props = defineProps<{ side?: 'left' }>()
const left = props.side === 'left'
const key = left ? 'notker.sideWidth' : 'notker.codeWidth'
const handle = ref<HTMLElement>()

const target = () => (left ? handle.value?.closest('main') : handle.value?.parentElement)

/** Pixels à esquerda; porcentagem do contêiner à direita. */
function apply(size: number) {
  const value = Math.round(left ? Math.min(600, Math.max(200, size)) : Math.min(75, Math.max(20, size)))
  target()?.style.setProperty(left ? '--side-width' : '--code-width', value + (left ? 'px' : '%'))
  try {
    localStorage.setItem(key, String(value))
  } catch {
    /* sessão privada */
  }
}
onMounted(() => {
  try {
    const value = Number(localStorage.getItem(key))
    if (value) apply(value)
  } catch {
    /* sessão privada */
  }
})

function at(x: number) {
  const box = target()!.getBoundingClientRect()
  apply(left ? x - box.left - 12 : ((box.right - x) / box.width) * 100)
}
function drag(event: PointerEvent) {
  if (handle.value?.hasPointerCapture(event.pointerId)) at(event.clientX)
}
/** Setas movem a divisória no sentido da tecla. */
function step(pixels: number) {
  const box = handle.value?.getBoundingClientRect()
  if (box) at(box.left + box.width / 2 + pixels)
}
</script>

<template>
  <div
    ref="handle"
    class="split-handle"
    :class="{ left }"
    role="separator"
    aria-orientation="vertical"
    tabindex="0"
    :aria-label="t('Redimensionar painéis')"
    :title="t('Redimensionar painéis')"
    @pointerdown.prevent="handle?.setPointerCapture($event.pointerId)"
    @pointermove="drag"
    @keydown.left.prevent.stop="step(-30)"
    @keydown.right.prevent.stop="step(30)"
  />
</template>

<style scoped>
.split-handle {
  flex: 0 0 8px;
  align-self: stretch;
  margin: 12px 2px 12px -10px;
  border-radius: 4px;
  cursor: col-resize;
  touch-action: none;
}
.split-handle.left {
  margin: 12px -10px 12px 2px;
  z-index: 1;
}
.split-handle:hover,
.split-handle:focus-visible,
.split-handle:active {
  background: var(--rubric-wash);
}
</style>
