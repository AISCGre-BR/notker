<script setup lang="ts">
import { t as translate } from './i18n'
import { Download, Minus, Plus, Printer } from '@lucide/vue'
import { clampTranspose, modernClefs, transposeLabel, type ModernOptions } from './modern'

const options = defineModel<ModernOptions>({ required: true })
defineProps<{ busy: boolean }>()
defineEmits<{ print: []; pdf: [] }>()
function change(next: Partial<ModernOptions>) {
  options.value = { ...options.value, ...next }
}
const transpose = (by: number) =>
  change({ transpose: clampTranspose(options.value.transpose + by) })
</script>
<template>
  <div class="context-strip modern-bar">
    <select
      class="sc-select"
      :aria-label="translate('Clave')"
      :value="options.modern"
      @change="
        change({ modern: ($event.target as HTMLSelectElement).value as ModernOptions['modern'] })
      "
    >
      <option v-for="(label, id) in modernClefs" :key="id" :value="id">{{ label }}</option>
    </select>
    <div class="transpose" role="group" :aria-label="translate('Transpor')">
      <span>{{ translate('Transpor') }}</span>
      <button
        class="sc-btn sc-btn--icon"
        :aria-label="translate('Transpor um semitom abaixo')"
        :title="translate('Transpor um semitom abaixo')"
        :disabled="options.transpose <= -12"
        @click="transpose(-1)"
      >
        <Minus />
      </button>
      <button
        class="sc-btn value"
        aria-live="polite"
        :title="translate('Voltar à altura original')"
        :disabled="!options.transpose"
        @click="change({ transpose: 0 })"
      >
        {{ transposeLabel(options.transpose) }}
      </button>
      <button
        class="sc-btn sc-btn--icon"
        :aria-label="translate('Transpor um semitom acima')"
        :title="translate('Transpor um semitom acima')"
        :disabled="options.transpose >= 12"
        @click="transpose(1)"
      >
        <Plus />
      </button>
    </div>
    <label class="check" :title="translate('O tracinho vertical sob a nota')">
      <input
        type="checkbox"
        :checked="options.ictus"
        @change="change({ ictus: ($event.target as HTMLInputElement).checked })"
      />Ictus
    </label>
    <span class="space" />
    <button class="sc-btn" :disabled="busy" @click="$emit('print')"><Printer />{{ translate('Imprimir…') }}</button>
    <button class="sc-btn sc-btn--elevated" :disabled="busy" @click="$emit('pdf')">
      <Download />{{ translate('Salvar PDF…') }}
    </button>
  </div>
</template>
<style scoped>
.transpose,
.check {
  display: flex;
  align-items: center;
  gap: 4px;
  white-space: nowrap;
}
.transpose > span {
  margin-right: 4px;
}
.value {
  min-width: 132px;
  justify-content: center;
}
.value:disabled {
  opacity: 1;
}
.space {
  flex: 1;
}
</style>
