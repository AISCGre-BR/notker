<script setup lang="ts">
import { t } from './i18n'
// Cor e tamanho de um texto só. Vazios, valem os do estilo da partitura.
import { RotateCcw } from '@lucide/vue'
import ColorField from './ColorField.vue'
import type { Ink } from './ink'
const props = defineProps<{ ink: Ink; base: Required<Ink>; disabled?: boolean }>()
const emit = defineEmits<{ change: [patch: Ink] }>()
function resize(event: Event) {
  const field = event.target as HTMLInputElement
  const points = Math.round(field.valueAsNumber * 10) / 10
  if (points >= 4 && points <= 72) {
    if (points !== (props.ink.points ?? props.base.points)) emit('change', { points })
  } else field.value = String(props.ink.points ?? props.base.points)
}
</script>

<template>
  <span class="ink">
    <ColorField
      :label="t('Cor deste texto')"
      :model-value="ink.color ?? base.color"
      :disabled="disabled"
      @commit="emit('change', { color: $event })"
    />
    <input
      type="number"
      min="4"
      max="72"
      step="0.5"
      :value="ink.points ?? base.points"
      :aria-label="t('Tamanho deste texto, em pontos')"
      :title="t('Tamanho, em pontos')"
      :disabled="disabled"
      @change="resize"
      @keydown.enter.prevent.stop="($event.target as HTMLInputElement).blur()"
    />pt
    <button
      v-if="ink.color || ink.points"
      type="button"
      class="sc-btn sc-btn--icon"
      :aria-label="t('Voltar ao estilo da partitura')"
      :title="t('Voltar à cor e ao tamanho do estilo')"
      :disabled="disabled"
      @click="emit('change', { color: undefined, points: undefined })"
    >
      <RotateCcw />
    </button>
  </span>
</template>

<style scoped>
.ink {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 12px;
}
input {
  width: 62px;
  height: 26px;
  padding: 2px 6px;
  color: var(--ink);
  background: var(--surface);
  border: 1px solid var(--rule);
  border-radius: var(--radius-sm);
  font: inherit;
  font-size: 13px;
}
</style>
