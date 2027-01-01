<script setup lang="ts">
import { t as translate } from './i18n'
import { lineGap } from './greciliae'
import { nextTick, onBeforeUnmount, ref, useId, watch } from 'vue'

const props = defineProps<{ comments: string[]; x: number; y: number; editable?: boolean }>()
const emit = defineEmits<{ edit: [] }>()
const id = useId()
const marker = ref<HTMLButtonElement>()
const popup = ref<HTMLElement>()
const visible = ref(false)
let timer: ReturnType<typeof setTimeout>

async function show() {
  clearTimeout(timer)
  visible.value = true
  await nextTick()
  if (!marker.value || !popup.value) return

  // O balão usa pixels da janela para manter a leitura em qualquer zoom.
  const rect = marker.value.getBoundingClientRect()
  const { offsetWidth: width, offsetHeight: height } = popup.value
  const left = Math.min(rect.left - 8, window.innerWidth - width - 12)
  const top = rect.top > height + 20 ? rect.top - height - 6 : rect.bottom + 6
  popup.value.style.left = Math.max(12, left) + 'px'
  popup.value.style.top = Math.min(top, window.innerHeight - height - 12) + 'px'
  window.addEventListener('scroll', close, true)
  window.addEventListener('resize', close)
}

function close(event?: Event) {
  if (event && event.target === popup.value) return
  clearTimeout(timer)
  visible.value = false
  window.removeEventListener('scroll', close, true)
  window.removeEventListener('resize', close)
}

function activate() {
  if (props.editable) {
    close()
    return emit('edit')
  }
  // O WebKit pode deixar o foco no controle anterior ao clicar num botão.
  marker.value?.focus()
  show()
}

function keepOpen() {
  clearTimeout(timer)
}

function leave() {
  // Permite mover o ponteiro até o balão para rolar uma anotação longa.
  timer = setTimeout(close, 140)
}

watch(
  () => props.comments,
  () => close(),
)
onBeforeUnmount(() => close())
</script>

<template>
  <foreignObject
    :transform="'translate(' + x + ' ' + y + ') scale(' + lineGap / 16 + ')'"
    x="-13"
    y="-13"
    width="26"
    height="26"
  >
    <button
      ref="marker"
      class="marker"
      tabindex="0"
      :aria-label="translate('Comentário: ') + comments.join(' · ') + (editable ? translate('. Enter para editar') : '')"
      :class="{ editable }"
      :aria-describedby="visible ? id : undefined"
      @mouseenter="show"
      @mouseleave="leave"
      @focus="show"
      @blur="close"
      @click.stop="activate"
      @keydown.space.stop
      @keydown.esc.stop="close"
    >
      <svg width="24" height="24" viewBox="-12 -12 24 24">
        <path
          d="M-6-8H6Q9-8 9-5V3Q9 6 6 6H-1L-6 10V6Q-9 6-9 3V-5Q-9-8-6-8Z"
          stroke="#93590e"
          stroke-linejoin="round"
        />
        <path
          d="M-4-3H4M-4 1H1"
          fill="none"
          stroke="#65370a"
          stroke-width="1.5"
          stroke-linecap="round"
        />
      </svg>
    </button>
    <Teleport to="body">
      <div
        v-if="visible"
        :id="id"
        ref="popup"
        class="comment"
        role="tooltip"
        @mouseenter="keepOpen"
        @mouseleave="leave"
      >
        <p v-for="(text, index) in comments" :key="index">{{ text }}</p>
        <small v-if="editable">{{ translate('Clique duplo no balão para editar') }}</small>
      </div>
    </Teleport>
  </foreignObject>
</template>

<style scoped>
.marker {
  /* O WebKit desloca elementos posicionados dentro de foreignObject. */
  position: static;
  width: 100%;
  height: 100%;
  outline-offset: -2px;
  cursor: help;
  fill: #ffda76;
}
.marker.editable {
  cursor: pointer;
}
.comment small {
  display: block;
  margin-top: 6px;
  color: var(--ink-muted);
  font-size: 12px;
}
.marker:hover,
.marker:focus-visible {
  fill: #ffbc40;
}
.comment {
  position: fixed;
  z-index: 10;
  width: max-content;
  max-width: min(310px, 90vw);
  max-height: 40vh;
  overflow: auto;
  padding: 12px 15px;
  border: 1px solid var(--rule);
  border-radius: var(--radius-lg);
  background: var(--surface-high);
  box-shadow: var(--highlight), var(--elev-3);
  color: var(--ink);
  font-size: 14px;
  line-height: 1.45;
  user-select: text;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
p {
  margin: 0;
}
p + p {
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--rule-soft);
}
</style>
