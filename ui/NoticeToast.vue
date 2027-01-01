<script setup lang="ts">
import { t as translate } from './i18n'
import { X } from '@lucide/vue'

// Confirmações somem sozinhas. Erros ficam até a pessoa fechar ou tentar de novo.
defineProps<{ message: string; error: boolean }>()
const emit = defineEmits<{ close: []; report: [] }>()
</script>

<template>
  <div v-if="error" role="alert" class="notice sc-toast sc-toast--error">
    <span class="sc-toast__dot" /><span class="message">{{ message }}</span>
    <button class="sc-toast__act" @click="emit('report')">{{ translate('Relatar') }}</button>
    <button
      class="sc-toast__act"
      :aria-label="translate('Fechar aviso')"
      :title="translate('Fechar aviso')"
      @click="emit('close')"
    >
      <X />
    </button>
  </div>
  <div v-else role="status" class="notice sc-toast">{{ message }}</div>
</template>

<style scoped>
.message {
  min-width: 0;
  overflow-wrap: anywhere;
}
.sc-toast__act {
  display: inline-flex;
  flex: none;
}
</style>
