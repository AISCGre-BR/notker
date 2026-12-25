<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import logo from './logo-completo.svg'

const emit = defineEmits<{ close: [] }>()
const version = ref('')
const copied = ref('')
const details = () => 'Notker ' + version.value + '\n' + navigator.userAgent
async function copy() {
  try {
    await navigator.clipboard.writeText(details())
    copied.value = 'Copiado. Cole na mensagem em que você descreve o problema.'
  } catch {
    copied.value = 'Não foi possível copiar. Selecione o texto acima.'
  }
}
function key(event: KeyboardEvent) {
  if (event.key === 'Escape') emit('close')
}
onMounted(async () => {
  window.addEventListener('keydown', key)
  version.value = await getVersion().catch(() => '')
})
onBeforeUnmount(() => window.removeEventListener('keydown', key))
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')">
    <section class="sc-dialog" role="dialog" aria-modal="true" aria-label="Sobre o Notker">
      <img class="logo" :src="logo" alt="" />
      <h2 class="sc-dialog__title">Notker {{ version }}</h2>
      <p class="sc-dialog__body">Editor de canto gregoriano em GABC.</p>
      <p class="sc-dialog__body">
        Software livre sob a licença GPL-3.0, sem garantia. As fontes incluídas seguem as próprias
        licenças (SIL OFL 1.1 e GUST).
      </p>
      <p class="sc-dialog__body">
        Encontrou um problema? Conte o que fez, o que esperava e o que aconteceu, e junte estes
        dados e o arquivo da partitura:
      </p>
      <pre class="details">{{ details() }}</pre>
      <p v-if="copied" role="status" class="sc-dialog__body">{{ copied }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn" @click="copy">Copiar dados</button>
        <span class="sc-spacer" />
        <button class="sc-btn sc-btn--filled" @click="emit('close')">Fechar</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overlay {
  z-index: 9;
}
.logo {
  display: block;
  width: 220px;
  height: auto;
  margin: 0 auto 14px;
}
.details {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  user-select: text;
  color: var(--ink-soft);
  font-size: 12px;
}
</style>
