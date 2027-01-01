<script setup lang="ts">
import { vDialog } from './dialog'
import { onMounted, ref } from 'vue'
import { Download, ExternalLink } from '@lucide/vue'
import { t } from './i18n'
import { downloadLabels, type UpdateCheck, type UpdatePackage } from './useUpdates'

defineProps<{ result?: UpdateCheck; checking: boolean; failed: boolean; openFailed: boolean; opening: boolean }>()
const emit = defineEmits<{ close: []; check: []; open: [packageId: UpdatePackage | null] }>()
const dialog = ref<HTMLElement>()
onMounted(() => dialog.value?.focus())
</script>

<template>
  <div class="overlay sc-backdrop update-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <section v-dialog ref="dialog" tabindex="-1" class="sc-dialog update-dialog" role="dialog" aria-modal="true" aria-labelledby="updates-title">
      <h2 id="updates-title" class="sc-dialog__title">{{ t('Atualizações do Notker') }}</h2>
      <p v-if="result" class="current-version">{{ t('Versão em uso') }}: {{ result.currentVersion }}</p>
      <p v-if="checking" role="status" class="sc-dialog__body">{{ t('Verificando atualizações…') }}</p>
      <p v-if="failed" role="status" class="sc-dialog__body">{{ t('Não foi possível verificar atualizações. Tente novamente quando estiver conectado.') }}</p>
      <template v-if="result?.available">
        <p class="sc-dialog__body" data-update-latest><strong>{{ t('Nova versão disponível') }} · Notker {{ result.available.version }}</strong></p>
        <p class="sc-dialog__body">{{ t('Baixe o pacote adequado ao seu sistema. Sua partitura continuará aberta.') }}</p>
        <div v-if="result.available.notes" class="update-notes">
          <h3>{{ t('Novidades') }}</h3>
          <p>{{ result.available.notes }}</p>
        </div>
        <div class="update-downloads">
          <button v-for="packageId in result.available.downloads" :key="packageId" class="sc-btn sc-btn--elevated"
            :data-update-package="packageId" :disabled="opening" @click="emit('open', packageId)">
            <Download />{{ t(downloadLabels[packageId]) }}
          </button>
          <button class="sc-btn sc-btn--elevated" data-update-release :disabled="opening" @click="emit('open', null)">
            <ExternalLink />{{ t('Ver versão no GitHub') }}
          </button>
        </div>
        <p v-if="openFailed" role="status" class="sc-dialog__body">{{ t('Não foi possível abrir o download. Tente novamente.') }}</p>
      </template>
      <p v-else-if="result && !checking && !failed" role="status" class="sc-dialog__body">{{ t('Você já está usando a versão mais recente disponível.') }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn" data-update-check :disabled="checking" @click="emit('check')">{{ t('Verificar novamente') }}</button>
        <button class="sc-btn sc-btn--filled" data-update-close @click="emit('close')">{{ t('Fechar') }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.update-backdrop { z-index: 9; }
.update-dialog { max-width: min(540px, calc(100vw - 32px)); max-height: calc(100vh - 32px); overflow: auto; outline: none; }
.current-version { color: var(--ink-muted); font-size: 13px; margin: 0 0 10px; }
.update-notes { border: 1px solid var(--rule-soft); border-radius: var(--radius-md); padding: 12px; margin: 12px 0; }
.update-notes h3 { font-size: 14px; margin: 0 0 6px; }
.update-notes p { max-height: 160px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; margin: 0; font-size: 13px; }
.update-downloads { display: flex; flex-wrap: wrap; gap: 8px; }
</style>
