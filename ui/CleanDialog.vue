<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { onMounted, ref, watch } from 'vue'
import CleanOptions from './CleanOptions.vue'
import { readClean, writeClean, type Clean } from './clean'
defineProps<{ busy: boolean; notice: string }>()
const emit = defineEmits<{ close: []; apply: [options: Clean] }>()
// As mesmas escolhas da busca no GregoBase, guardadas neste computador.
const options = ref(readClean())
watch(options, writeClean, { deep: true })
const dialog = ref<HTMLFormElement>()
onMounted(() => dialog.value?.focus())
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form v-dialog
      ref="dialog"
      tabindex="-1"
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="clean-title"
      @submit.prevent="emit('apply', options)"
    >
      <h2 id="clean-title" class="sc-dialog__title">{{ translate('Retirar sinais da partitura') }}</h2>
      <div class="dialog-body">
        <p class="hint">{{ translate('Vale para a peça inteira. As notas e as barras ficam, e Ctrl+Z desfaz.') }}</p>
        <CleanOptions v-model="options" />
      </div>
      <p v-if="notice" class="alert" role="alert">{{ notice }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn sc-btn--elevated" type="button" @click="emit('close')">{{ translate('Cancelar') }}</button>
        <button class="sc-btn sc-btn--filled" type="submit" :disabled="busy">
          {{ translate('Aplicar') }}
        </button>
      </div>
    </form>
  </div>
</template>

<style scoped>
.sc-dialog {
  outline: none;
}
</style>
