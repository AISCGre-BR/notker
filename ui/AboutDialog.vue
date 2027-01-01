<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import audioNotice from './audio/NOTICE.txt?raw'
import { enhancedPlaybackReady } from './preferences'

const emit = defineEmits<{ close: [] }>()
const version = ref('')
const copied = ref('')
const details = () => 'Notker ' + version.value + '\n' + navigator.userAgent
async function copy() {
  try {
    await navigator.clipboard.writeText(details())
    copied.value = translate('Copiado. Cole na mensagem em que você descreve o problema.')
  } catch {
    copied.value = translate('Não foi possível copiar. Selecione o texto acima.')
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
    <section v-dialog class="sc-dialog" role="dialog" aria-modal="true" :aria-label="translate('Sobre o Notker')">
      <span class="notker-logo" aria-hidden="true"></span>
      <h2 class="sc-dialog__title">Notker {{ version }}</h2>
      <p class="sc-dialog__body">{{ translate('Editor de canto gregoriano em GABC.') }}</p>
      <p class="sc-dialog__body">
        {{ translate('Software livre sob a licença GPL-3.0, sem garantia. As fontes incluídas seguem as próprias licenças (SIL OFL 1.1 e GUST).') }}
      </p>
      <details v-if="enhancedPlaybackReady" class="sc-dialog__body audio-license">
        <summary>{{ translate('Licença e créditos das amostras sonoras') }}</summary>
        <pre class="details">{{ audioNotice }}</pre>
      </details>
      <p class="sc-dialog__body">
        {{ translate('Encontrou um problema? Use Ajuda › Enviar sugestão ou problema. Estes dados já vão no relato:') }}
      </p>
      <pre class="details">{{ details() }}</pre>
      <p v-if="copied" role="status" class="sc-dialog__body">{{ copied }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn" @click="copy">{{ translate('Copiar dados') }}</button>
        <span class="sc-spacer" />
        <button class="sc-btn sc-btn--filled" @click="emit('close')">{{ translate('Fechar') }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overlay {
  z-index: 9;
}
.notker-logo {
  width: 220px;
  margin: 0 auto 14px;
}
.audio-license > pre {
  max-height: 14rem;
  overflow: auto;
}
.details {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  user-select: text;
  color: var(--ink-soft);
  font-size: 12px;
}
</style>
