<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { tourSteps } from './tour'
import type { ToolbarTabId } from './toolbar'
const emit = defineEmits<{ close: []; tab: [value: ToolbarTabId | undefined] }>()
const at = ref(0)
const step = computed(() => tourSteps[at.value])
const last = computed(() => at.value === tourSteps.length - 1)
const card = ref<HTMLElement>()
const next = ref<HTMLButtonElement>()
const spot = ref<Record<string, string>>()
const place = ref<Record<string, string>>({})
const margin = 12

async function locate() {
  // A categoria é temporária: não altera a aba nem as preferências do editor.
  emit('tab', step.value.tab)
  await nextTick()
  const target = step.value.target && document.querySelector(step.value.target)
  if (target && step.value.tab) target.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  const rect = target ? target.getBoundingClientRect() : undefined
  spot.value = rect && {
    left: rect.left - 6 + 'px',
    top: rect.top - 6 + 'px',
    width: rect.width + 12 + 'px',
    height: rect.height + 12 + 'px',
  }
  await nextTick()
  if (!card.value) return
  const { offsetWidth: w, offsetHeight: h } = card.value
  let left = (window.innerWidth - w) / 2
  let top = (window.innerHeight - h) / 2
  if (rect) {
    left = rect.left + rect.width / 2 - w / 2
    top = rect.bottom + 6 + margin
    if (top + h + margin > window.innerHeight) top = rect.top - 6 - margin - h
    // Um alvo alto, como o painel, deixa o cartão ao lado.
    if (top < margin) {
      top = rect.top + 24
      left = rect.right + 6 + margin
    }
  }
  const clamp = (value: number, limit: number) => Math.max(margin, Math.min(value, limit - margin))
  place.value = {
    left: clamp(left, window.innerWidth - w) + 'px',
    top: clamp(top, window.innerHeight - h) + 'px',
  }
}
function go(delta: number) {
  if (at.value + delta >= tourSteps.length) return emit('close')
  at.value = Math.max(0, at.value + delta)
}
function key(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
  else if (event.key === 'ArrowRight') go(1)
  else if (event.key === 'ArrowLeft') go(-1)
  else return
  event.preventDefault()
  event.stopPropagation()
}
watch(at, async () => {
  await locate()
  next.value?.focus()
})
const relocate = () => void locate()
onMounted(async () => {
  window.addEventListener('resize', relocate)
  await locate()
  next.value?.focus()
})
onBeforeUnmount(() => window.removeEventListener('resize', relocate))
</script>

<template>
  <div class="tour" :class="{ plain: !spot }" @keydown="key">
    <div v-if="spot" class="spot" :style="spot"></div>
    <section v-dialog
      ref="card"
      class="sc-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="tour-title"
      aria-describedby="tour-text"
      :style="place"
    >
      <h2 id="tour-title" class="sc-dialog__title">{{ translate(step.title) }}</h2>
      <p id="tour-text" class="sc-dialog__body" aria-live="polite">{{ translate(step.text) }}</p>
      <div class="sc-dialog__actions">
        <small>{{ translate('Passo {current} de {total}').replace('{current}', String(at + 1)).replace('{total}', String(tourSteps.length)) }}</small>
        <button v-if="!last" type="button" class="sc-btn" @click="emit('close')">{{ translate('Sair do tour') }}</button>
        <button v-if="at" type="button" class="sc-btn sc-btn--elevated" @click="go(-1)">{{ translate('Voltar') }}</button>
        <button ref="next" type="button" class="sc-btn sc-btn--filled" @click="go(1)">
          {{ translate(last ? 'Começar a usar' : 'Avançar') }}
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.tour {
  position: fixed;
  inset: 0;
  z-index: 40;
  overflow: hidden;
}
.plain {
  background: rgb(20 12 6 / 45%);
}
.spot {
  position: absolute;
  border-radius: var(--radius-md);
  box-shadow:
    0 0 0 3px var(--rubric),
    0 0 0 9999px rgb(20 12 6 / 45%);
  transition: all var(--dur) var(--ease);
}
.sc-dialog {
  position: absolute;
  width: min(380px, calc(100vw - 24px));
  margin: 0;
}
.sc-dialog__actions small {
  margin-right: auto;
  align-self: center;
  color: var(--ink-muted);
}
@media (prefers-reduced-motion: reduce) {
  .spot {
    transition: none;
  }
}
</style>
