<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { invoke } from './timing'
import {
  feedbackDraft as text,
  feedbackEmail,
  feedbackKinds,
  mailLink,
  reportText,
  withoutImages,
  type FeedbackKind,
} from './feedback'
import { errorReport } from './errors'

const props = defineProps<{ kind: FeedbackKind; score: boolean; lastError: string; document?: string; project?: boolean; piece?: number }>()
const emit = defineEmits<{ close: [] }>()
const kind = ref(props.kind)
const technical = ref(true)
const attach = ref<'' | 'piece' | 'project'>('')
const version = ref('')
const panics = ref('')
const gabc = ref('')
const file = ref('')
const status = ref('')
const error = ref('')
const field = ref<HTMLTextAreaElement>()
onMounted(async () => {
  field.value?.focus()
  version.value = await getVersion().catch(() => '')
  panics.value = await invoke<string>('internal_failures').catch(() => '')
})
const report = computed(() =>
  reportText({
    kind: kind.value,
    text: text.value,
    details: technical.value
      ? 'Notker ' +
        version.value +
        '\n' +
        navigator.userAgent +
        (props.document ? '\nDocumento: ' + props.document : '') +
        (props.lastError ? '\nÚltimo erro: ' + props.lastError : '') +
        (errorReport() ? '\n\nErros recentes:\n' + errorReport() : '') +
        (panics.value ? '\n\nFalhas internas:\n' + panics.value : '')
      : undefined,
    gabc: attach.value === 'piece' ? gabc.value : undefined,
    project: attach.value === 'project' ? file.value : undefined,
  }),
)
async function read() {
  error.value = ''
  const choice = attach.value
  if (!choice) return
  try {
    // `recovery_text` devolve o documento aberto inteiro.
    if (choice === 'piece' && props.project)
      gabc.value = (await invoke<[string]>('gabc_source', { piece: props.piece ?? 0 }))[0]
    else {
      const text = (await invoke<[string, string]>('recovery_text'))[0]
      if (choice === 'project') file.value = withoutImages(text)
      else gabc.value = text
    }
  } catch (e) {
    attach.value = ''
    error.value = translate('Não foi possível ler a partitura. ') + String(e)
  }
}
async function copy() {
  status.value = error.value = ''
  try {
    await navigator.clipboard.writeText(report.value)
    status.value = translate('Relato copiado. Cole-o na mensagem que você vai enviar.')
    return true
  } catch {
    error.value = translate('Não foi possível copiar. Abra a prévia e selecione o texto.')
    return false
  }
}
async function send() {
  const { url, paste } = mailLink(feedbackEmail, kind.value, report.value)
  if (paste && !(await copy())) return
  status.value = error.value = ''
  try {
    await invoke('open_mail', { url })
    status.value = paste
      ? 'O relato é longo e foi copiado. Cole-o na mensagem aberta e envie.'
      : 'Confira a mensagem no seu programa de e-mail e envie.'
  } catch (e) {
    error.value = `${String(e)} Copie o relato e envie para ${feedbackEmail}.`
  }
}
</script>

<template>
  <div class="overlay sc-backdrop" @keydown.esc.stop="emit('close')">
    <section v-dialog
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="feedback-title"
    >
      <h2 id="feedback-title" class="sc-dialog__title">{{ translate('Enviar sugestão ou problema') }}</h2>
      <div class="dialog-body">
        <div class="sc-seg kinds" role="group" :aria-label="translate('Tipo de relato')">
          <button
            v-for="(label, id) in feedbackKinds"
            :key="id"
            :aria-pressed="kind === id"
            @click="kind = id"
          >
            {{ label }}
          </button>
        </div>
        <label for="feedback-text">{{
          kind === 'problem'
            ? translate('O que você fez, o que esperava e o que aconteceu?')
            : translate('O que você gostaria de fazer no Notker?')
        }}</label>
        <textarea id="feedback-text" ref="field" v-model="text" class="sc-textarea" rows="6" />
        <label class="check">
          <input v-model="technical" type="checkbox" />{{ translate('Incluir a versão, o sistema e os erros recentes') }}
        </label>
        <label v-if="score && project" class="check">
          {{ translate('Anexar ao relato') }}
          <select v-model="attach" class="sc-select" data-attach @change="read">
            <option value="">{{ translate('Nada') }}</option>
            <option value="piece">{{ translate('A peça aberta (GABC)') }}</option>
            <option value="project">{{ translate('O projeto inteiro, sem as imagens') }}</option>
          </select>
        </label>
        <label v-else-if="score" class="check">
          <input type="checkbox" :checked="!!attach" @change="attach = ($event.target as HTMLInputElement).checked ? 'piece' : ''; read()" />{{ translate('Incluir o GABC da partitura aberta') }}
        </label>
        <details>
          <summary>{{ translate('Ver o que será enviado') }}</summary>
          <pre>{{ report }}</pre>
        </details>
        <p v-if="error" class="alert" role="alert">{{ error }}</p>
        <p v-else role="status" class="hint">{{ status }}</p>
      </div>
      <div class="sc-dialog__actions">
        <button class="sc-btn" @click="emit('close')">{{ translate('Fechar') }}</button>
        <span class="sc-spacer" />
        <button
          class="sc-btn"
          :class="feedbackEmail ? 'sc-btn--elevated' : 'sc-btn--filled'"
          :disabled="!text.trim()"
          @click="copy"
        >
          {{ translate('Copiar relato') }}
        </button>
        <button
          v-if="feedbackEmail"
          class="sc-btn sc-btn--filled"
          :disabled="!text.trim()"
          @click="send"
        >
          {{ translate('Abrir no e-mail') }}
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.kinds {
  justify-self: start;
}
.sc-textarea {
  width: 100%;
  resize: vertical;
}
summary {
  cursor: pointer;
}
pre {
  max-height: 200px;
  overflow: auto;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  user-select: text;
  color: var(--ink-soft);
  font-size: 12px;
}
</style>
