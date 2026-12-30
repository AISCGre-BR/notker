<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { invoke } from '@tauri-apps/api/core'
import {
  feedbackDraft as text,
  feedbackEmail,
  feedbackKinds,
  mailLink,
  reportText,
  type FeedbackKind,
} from './feedback'

const props = defineProps<{ kind: FeedbackKind; score: boolean; lastError: string }>()
const emit = defineEmits<{ close: [] }>()
const kind = ref(props.kind)
const technical = ref(true)
const attach = ref(false)
const version = ref('')
const gabc = ref('')
const status = ref('')
const error = ref('')
const field = ref<HTMLTextAreaElement>()
onMounted(async () => {
  field.value?.focus()
  version.value = await getVersion().catch(() => '')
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
        (props.lastError ? '\nÚltimo erro: ' + props.lastError : '')
      : undefined,
    gabc: attach.value ? gabc.value : undefined,
  }),
)
async function toggleScore() {
  error.value = ''
  if (!attach.value) return
  try {
    gabc.value = (await invoke<[string, string]>('recovery_text'))[0]
  } catch (e) {
    attach.value = false
    error.value = 'Não foi possível ler a partitura. ' + String(e)
  }
}
async function copy() {
  status.value = error.value = ''
  try {
    await navigator.clipboard.writeText(report.value)
    status.value = 'Relato copiado. Cole-o na mensagem que você vai enviar.'
    return true
  } catch {
    error.value = 'Não foi possível copiar. Abra a prévia e selecione o texto.'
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
    <section
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="feedback-title"
    >
      <h2 id="feedback-title" class="sc-dialog__title">{{ translate('Enviar sugestão ou problema') }}</h2>
      <div class="dialog-body">
        <div class="sc-seg kinds" role="group" aria-label="Tipo de relato">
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
            ? 'O que você fez, o que esperava e o que aconteceu?'
            : 'O que você gostaria de fazer no Notker?'
        }}</label>
        <textarea id="feedback-text" ref="field" v-model="text" class="sc-textarea" rows="6" />
        <label class="check">
          <input v-model="technical" type="checkbox" />Incluir a versão, o sistema e o último erro
        </label>
        <label v-if="score" class="check">
          <input v-model="attach" type="checkbox" @change="toggleScore" />Incluir o GABC da
          partitura aberta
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
          Copiar relato
        </button>
        <button
          v-if="feedbackEmail"
          class="sc-btn sc-btn--filled"
          :disabled="!text.trim()"
          @click="send"
        >
          Abrir no e-mail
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
