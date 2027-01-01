<script setup lang="ts">
/** Uma imagem do folheto, no lugar do centro. */
import { X } from '@lucide/vue'
import { t } from './i18n'

defineProps<{ name: string; src: string }>()
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <section class="image-preview sc-panel" :aria-label="name" @keydown.esc.stop="emit('close')">
    <div class="sc-panel__head">
      <h2 class="sc-panel__title">{{ name }}</h2>
      <button class="sc-btn sc-btn--icon" :title="t('Fechar')" :aria-label="t('Fechar')" @click="emit('close')">
        <X />
      </button>
    </div>
    <div class="body"><img :src="src" :alt="name" /></div>
  </section>
</template>

<style scoped>
.image-preview { flex: 1; display: flex; flex-direction: column; margin: 12px; min-width: 0; min-height: 0; }
.sc-panel__head { flex: none; display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.body { flex: 1; min-height: 0; overflow: auto; display: flex; padding: 12px; }
img { margin: auto; max-width: 100%; max-height: 100%; object-fit: contain; box-shadow: 0 1px 6px #0003; }
</style>
