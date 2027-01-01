<script setup lang="ts">
import { t as translate } from './i18n'
// Um botão com a cor atual. Ele abre as cores oficiais, as salvas e a escolha livre.
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { Star, X } from '@lucide/vue'
import {
  forgetColor,
  isOfficial,
  officialColors,
  readColor,
  saveColor,
  savedColors,
} from './colors'

defineOptions({ inheritAttrs: false })
defineProps<{ label: string; disabled?: boolean }>()
const color = defineModel<string>({ required: true })
/** A cor foi escolhida. Enquanto se arrasta no seletor do sistema, só o modelo muda. */
const emit = defineEmits<{ commit: [color: string] }>()
const button = ref<HTMLButtonElement>()
const box = ref<HTMLElement>()
const place = ref<{ left: number; top: number }>()
const kept = computed(() => isOfficial(color.value) || savedColors.value.includes(color.value))

async function toggle() {
  if (place.value) return close()
  const at = button.value!.getBoundingClientRect()
  place.value = {
    left: Math.max(8, Math.min(at.left, window.innerWidth - 256)),
    top: Math.max(8, Math.min(at.bottom + 4, window.innerHeight - 290)),
  }
  window.addEventListener('pointerdown', outside, true)
  await nextTick()
  box.value?.focus()
}
// O seletor do sistema é outra janela: esta perde o foco, e o campo precisa continuar montado.
// Ele avisa a cada cor provada. A escolha só é gravada na volta, em uma única mudança.
let native: { before: string; value: string } | undefined
function openNative() {
  finish()
  native = { before: color.value, value: color.value }
  window.addEventListener('focus', finish)
}
function preview(event: Event) {
  const value = typed(event)
  native ??= { before: color.value, value }
  native.value = color.value = value
}
function finish() {
  window.removeEventListener('focus', finish)
  const chosen = native
  native = undefined
  if (chosen && chosen.value !== chosen.before) emit('commit', chosen.value)
}
/** Sem outra janela em foco, a mudança já é a definitiva. */
function changed(event: Event) {
  preview(event)
  if (document.hasFocus()) finish()
}
function close() {
  finish()
  place.value = undefined
  window.removeEventListener('pointerdown', outside, true)
}
function outside(event: Event) {
  const target = event.target as Node
  if (!box.value?.contains(target) && !button.value?.contains(target)) close()
}
function choose(value: string) {
  native = undefined
  color.value = value
  emit('commit', value)
  close()
  button.value?.focus()
}
function escape() {
  close()
  button.value?.focus()
}
const typed = (event: Event) => (event.target as HTMLInputElement).value
function write(event: Event) {
  const value = readColor(typed(event))
  if (value) choose(value)
  else (event.target as HTMLInputElement).value = color.value
}
onBeforeUnmount(close)
</script>

<template>
  <button
    ref="button"
    v-bind="$attrs"
    type="button"
    class="color-field"
    :aria-label="label"
    :title="label + ' · ' + color"
    aria-haspopup="dialog"
    :aria-expanded="!!place"
    :disabled="disabled"
    @click.prevent="toggle"
  >
    <span :style="{ background: color }" />
  </button>
  <Teleport to="body">
    <div
      v-if="place"
      ref="box"
      class="color-box sc-menu"
      role="dialog"
      :aria-label="label"
      tabindex="-1"
      :style="{ left: place.left + 'px', top: place.top + 'px' }"
      @keydown.stop
      @keydown.esc.stop.prevent="escape"
    >
      <button
        v-for="[value, name] in officialColors"
        :key="value"
        type="button"
        class="official"
        :aria-pressed="value === color"
        @click="choose(value)"
      >
        <span class="swatch" :style="{ background: value }" />{{ name }}
      </button>
      <h4>{{ translate('Cores salvas') }}</h4>
      <div v-if="savedColors.length" class="saved">
        <span v-for="value in savedColors" :key="value">
          <button
            type="button"
            class="swatch"
            :style="{ background: value }"
            :aria-label="translate('Usar ') + value"
            :title="value"
            :aria-pressed="value === color"
            @click="choose(value)"
          /><button
            type="button"
            class="forget"
            :aria-label="translate('Esquecer ') + value"
            :title="translate('Tirar das cores salvas')"
            @click="forgetColor(value)"
          >
            <X />
          </button>
        </span>
      </div>
      <p v-else>{{ translate('Escolha uma cor abaixo e use a estrela para guardá-la.') }}</p>
      <div class="free">
        <input
          type="color"
          :value="color"
          :aria-label="translate('Escolher outra cor')"
          :title="translate('Escolher outra cor')"
          @click="openNative"
          @input="preview"
          @change="changed"
        />
        <input
          class="sc-input"
          :value="color"
          :aria-label="translate('Código da cor')"
          spellcheck="false"
          @change="write"
          @keydown.enter.prevent="write"
        />
        <button
          type="button"
          class="sc-btn sc-btn--icon"
          :aria-label="translate('Salvar cor')"
          :title="kept ? translate('Esta cor já está na lista') : translate('Salvar esta cor')"
          :disabled="kept"
          @click="saveColor(color)"
        >
          <Star />
        </button>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.color-field {
  flex: none;
  width: 44px;
  height: 24px;
  min-height: 0;
  padding: 2px;
  background: var(--surface);
  border: 1px solid var(--rule);
  border-radius: var(--radius-sm);
  box-shadow: none;
}
.color-field span {
  display: block;
  width: 100%;
  height: 100%;
  border-radius: 2px;
}
.color-field:disabled {
  opacity: 0.5;
}
.color-box {
  position: fixed;
  z-index: 60;
  width: 248px;
  padding: 8px;
  outline: none;
  font-size: 13px;
}
h4 {
  margin: 8px 6px 4px;
  color: var(--ink-soft);
  font-size: 12px;
  font-weight: 600;
}
p {
  margin: 0 6px 4px;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}
.official {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  gap: 8px;
  width: 100%;
  min-height: 28px;
  padding: 2px 6px;
  background: none;
  box-shadow: none;
  text-align: left;
}
.official:hover,
.official[aria-pressed='true'] {
  background: var(--rubric-wash);
}
.swatch {
  flex: none;
  width: 22px;
  height: 22px;
  min-height: 0;
  padding: 0;
  border: 1px solid var(--rule-strong);
  border-radius: var(--radius-sm);
  box-shadow: none;
}
.swatch[aria-pressed='true'] {
  outline: 2px solid var(--rubric);
  outline-offset: 1px;
}
.saved {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  padding: 4px 6px;
}
.saved > span {
  position: relative;
  display: flex;
}
.forget {
  position: absolute;
  top: -7px;
  right: -7px;
  display: none;
  width: 14px;
  height: 14px;
  min-height: 0;
  padding: 1px;
  color: white;
  background: var(--ink-soft);
  border-radius: 50%;
}
.saved > span:hover .forget,
.forget:focus-visible {
  display: block;
}
.forget svg {
  display: block;
  width: 12px;
  height: 12px;
}
.free {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 8px;
  padding: 8px 6px 0;
  border-top: 1px solid var(--rule-soft);
}
.free input[type='color'] {
  flex: none;
  width: 40px;
  height: 30px;
  padding: 2px;
  background: var(--surface);
  border: 1px solid var(--rule);
  border-radius: var(--radius-sm);
}
.free .sc-input {
  flex: 1;
  min-width: 0;
  height: 30px;
}
</style>
