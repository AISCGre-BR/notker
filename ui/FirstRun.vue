<script setup lang="ts">
import { vDialog } from './dialog'
import { onMounted, ref } from 'vue'
import { ArrowRight } from '@lucide/vue'
import { t } from './i18n'
import InitialPreferences from './InitialPreferences.vue'
import type { Preferences } from './preferences'
import type { Theme } from './theme'
const props = defineProps<{ preferences: Preferences; theme: Theme }>()
const emit = defineEmits<{ complete: [preferences: Preferences]; theme: [theme: Theme] }>()
const draft = ref({ ...props.preferences })
const dialog = ref<HTMLElement>()
onMounted(() => dialog.value?.focus())
</script>

<template>
  <div class="overlay sc-backdrop first-run-backdrop">
    <section v-dialog ref="dialog" class="sc-dialog first-run" tabindex="-1" role="dialog" aria-modal="true" aria-labelledby="first-run-title">
      <div class="setup-header">
        <span class="notker-logo" role="img" aria-label="Notker"></span>
        <h1 id="first-run-title">{{ t('Bem-vindo ao Notker') }}</h1>
        <p>{{ t('Escolha como prefere trabalhar. Você pode mudar tudo depois em Configurações.') }}</p>
      </div>
      <div class="setup-body">
        <InitialPreferences v-model="draft" section="language" :theme="theme" />
        <fieldset>
          <legend>{{ t('Identificação') }}</legend>
          <InitialPreferences v-model="draft" section="identity" :theme="theme" />
          <InitialPreferences v-model="draft" section="author" :theme="theme" />
        </fieldset>
        <fieldset>
          <legend>{{ t('Salvamento') }}</legend>
          <InitialPreferences v-model="draft" section="folder" :theme="theme" />
        </fieldset>
        <fieldset class="export-field">
          <legend>{{ t('Arquivos exportados') }}</legend>
          <InitialPreferences v-model="draft" section="export" :theme="theme" />
        </fieldset>
        <fieldset>
          <legend>{{ t('Interface') }}</legend>
          <InitialPreferences v-model="draft" section="interface" :theme="theme" @theme="emit('theme', $event)" />
        </fieldset>
        <fieldset>
          <legend>{{ t('Ao abrir o Notker') }}</legend>
          <InitialPreferences v-model="draft" section="startup" :theme="theme" />
        </fieldset>
        <fieldset>
          <legend>{{ t('Som') }}</legend>
          <InitialPreferences v-model="draft" section="sound" :theme="theme" />
        </fieldset>
      </div>
      <div class="sc-dialog__actions setup-actions">
        <button class="sc-btn sc-btn--filled" @click="emit('complete', draft)">{{ t('Começar a usar') }}<ArrowRight /></button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.first-run-backdrop { padding: 16px; align-content: center; }
.first-run { width: min(760px, calc(100vw - 32px)); max-height: calc(100vh - 32px); display: flex; flex-direction: column; outline: none; }
.setup-header { padding: 4px 4px 10px; }
.notker-logo { width: 132px; margin-bottom: 14px; }
h1 { font-family: var(--font-serif); font-size: 26px; font-weight: 600; margin: 0; }
p { color: var(--ink-muted); margin: 6px 0 0; }
.setup-body { display: grid; gap: 12px; padding: 6px 4px 12px; overflow: auto; min-height: 0; }
fieldset { display: grid; gap: 8px; border: 1px solid var(--rule-soft); border-radius: var(--radius-md); padding: 10px 14px 12px; margin: 0; min-width: 0; }
legend { font-weight: 600; padding: 0 6px; color: var(--ink-soft); }
.export-field { background: var(--rubric-wash); }
.setup-actions { flex: none; }
@media (max-height: 580px) { .setup-header { padding-top: 10px; } .notker-logo { width: 100px; margin-bottom: 6px; } }
</style>
