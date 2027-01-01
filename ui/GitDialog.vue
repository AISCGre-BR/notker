<script setup lang="ts">
import { vDialog } from './dialog'
import { onMounted, ref } from 'vue'
import { invoke } from './timing'
import { t } from './i18n'

defineProps<{ dirty: boolean }>()
const emit = defineEmits<{ close: [] }>()
type GitInfo = {
  state: 'ready' | 'outside' | 'missing' | 'unsaved' | 'error'
  branch: string
  root: string
  status: string
  history: string
  staged: string
  unstaged: string
  truncated: boolean
}
const info = ref<GitInfo>()
const loading = ref(false)
const failed = ref(false)
const dialog = ref<HTMLElement>()
const messages = {
  outside: 'O arquivo não está em um repositório Git acessível.',
  missing: 'O Git não está instalado ou não está disponível no PATH.',
  unsaved: 'Salve a partitura antes de consultar o Git.',
  error: 'Não foi possível consultar as alterações do arquivo.',
}
async function refresh() {
  if (loading.value) return
  loading.value = true
  failed.value = false
  info.value = undefined
  try {
    info.value = await invoke<GitInfo>('git_document')
  } catch {
    failed.value = true
  } finally {
    loading.value = false
  }
}
onMounted(() => {
  dialog.value?.focus()
  void refresh()
})
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')">
    <section v-dialog
      ref="dialog"
      class="sc-dialog git-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="git-title"
      tabindex="-1"
      @keydown.esc.stop="emit('close')"
    >
      <h2 id="git-title" class="sc-dialog__title">{{ t('Histórico e alterações (Git)') }}</h2>
      <p v-if="dirty" class="sc-dialog__body">
        {{ t('O Git mostra a versão salva no disco. Salve para incluir as alterações do editor.') }}
      </p>
      <p v-if="loading" role="status" class="sc-dialog__body">{{ t('Consultando Git…') }}</p>
      <p v-else-if="failed" role="status" class="sc-dialog__body">{{ t(messages.error) }}</p>
      <p v-else-if="info && info.state !== 'ready'" role="status" class="sc-dialog__body">
        {{ t(messages[info.state]) }}
      </p>
      <template v-else-if="info">
        <p class="git-root" :title="info.root">{{ info.root }}</p>
        <p>
          <strong>{{ t('Branch') }}:</strong> {{ info.branch || '—' }}
        </p>
        <p v-if="!info.status">{{ t('Nenhuma alteração no arquivo salvo.') }}</p>
        <pre v-else class="git-status">{{ info.status }}</pre>
        <p v-if="info.status.startsWith('??')">{{ t('Arquivo ainda não rastreado pelo Git.') }}</p>
        <p v-if="info.status.startsWith('!!')">{{ t('Arquivo ignorado pelo Git.') }}</p>
        <details open v-if="info.unstaged">
          <summary>{{ t('Alterações não preparadas') }}</summary>
          <pre>{{ info.unstaged }}</pre>
        </details>
        <details open v-if="info.staged">
          <summary>{{ t('Alterações preparadas') }}</summary>
          <pre>{{ info.staged }}</pre>
        </details>
        <details open>
          <summary>{{ t('Histórico') }}</summary>
          <pre v-if="info.history">{{ info.history }}</pre>
          <p v-else>{{ t('Nenhuma revisão registrada para este arquivo.') }}</p>
        </details>
        <p v-if="info.truncated" role="status">
          {{ t('Resultado longo: parte do conteúdo foi omitida.') }}
        </p>
      </template>
      <div class="sc-dialog__actions">
        <button class="sc-btn" :disabled="loading" @click="refresh">{{ t('Atualizar') }}</button>
        <button class="sc-btn sc-btn--filled" @click="emit('close')">{{ t('Fechar') }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.git-dialog {
  width: min(760px, calc(100vw - 32px));
  max-width: none;
  max-height: calc(100vh - 32px);
  overflow: auto;
  outline: none;
}
.git-root {
  overflow-wrap: anywhere;
  color: var(--ink-muted);
  font-size: 13px;
}
.git-dialog details {
  margin: 12px 0;
}
.git-dialog summary {
  cursor: pointer;
  font-weight: 600;
}
.git-dialog pre {
  font: 12px/1.5 monospace;
  white-space: pre;
  overflow: auto;
  max-height: 230px;
  user-select: text;
  border: 1px solid var(--rule-soft);
  border-radius: var(--radius-md);
  padding: 8px;
}
</style>
