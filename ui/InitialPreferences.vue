<script setup lang="ts">
import { language, t } from './i18n'
import { onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { changeInterfaceProfile, startScreens, startViews, type Preferences } from './preferences'
import { themes, type Theme } from './theme'

const props = defineProps<{ theme: Theme; section: 'language' | 'identity' | 'author' | 'interface' | 'startup' | 'sound' | 'folder' | 'export' }>()
const preferences = defineModel<Preferences>({ required: true })
const emit = defineEmits<{ theme: [value: Theme] }>()
function set(change: Partial<Preferences>) {
  preferences.value = { ...preferences.value, ...change }
}
const defaultFolder = ref('')
const folderPending = ref(false)
const folderError = ref(false)
onMounted(async () => {
  if (props.section !== 'folder') return
  try { defaultFolder.value = await invoke<string>('default_score_folder') }
  catch { /* Mostra a descrição localizada se o sistema não fornecer o caminho. */ }
})
async function chooseFolder() {
  if (folderPending.value) return
  folderPending.value = true
  folderError.value = false
  try {
    const folder = await invoke<string | null>('choose_score_folder', { current: preferences.value.scoreFolder || null })
    if (folder) set({ scoreFolder: folder })
  } catch { folderError.value = true }
  finally { folderPending.value = false }
}
function toggleAuthor(checked: boolean) {
  set({ includeAuthor: checked, ...(checked && !preferences.value.author.trim() ? { author: preferences.value.displayName } : {}) })
}
</script>

<template>
  <div v-if="section === 'language'" class="initial-fields">
    <label class="preference-row">
      <span>{{ t('Idioma') }}</span>
      <select class="sc-select" v-model="language">
        <option value="pt-BR">Português (Brasil)</option>
        <option value="en">English</option>
        <option value="it">Italiano</option>
      </select>
    </label>
  </div>
  <div v-else-if="section === 'identity'" class="initial-fields">
    <label class="preference-row">
      <span>{{ t('Como podemos chamar você?') }}<small>{{ t('Só aparece na interface do Notker.') }}</small></span>
      <input class="sc-input" name="display-name" maxlength="80" autocomplete="nickname"
        :placeholder="t('Nome ou apelido (opcional)')" :value="preferences.displayName"
        @change="set({ displayName: ($event.target as HTMLInputElement).value.trim() })" />
    </label>
  </div>
  <div v-else-if="section === 'author'" class="initial-fields">
    <label class="preference-row">
      <span>{{ t('Nome do autor') }}<small>{{ t('Nome usado para identificar seu trabalho de edição, separado da saudação.') }}</small></span>
      <input class="sc-input" name="author" maxlength="180" :placeholder="t('Opcional')"
        :value="preferences.author" @change="set({ author: ($event.target as HTMLInputElement).value.trim() })" />
    </label>
    <label class="preference-row">
      <span>{{ t('Incluir meu nome nas partituras exportadas') }}<small>{{ t('Grava o nome nos metadados de PDF, PNG e SVG, sem alterar a autoria do canto no GABC.') }}</small></span>
      <input type="checkbox" name="include-author" :checked="preferences.includeAuthor"
        @change="toggleAuthor(($event.target as HTMLInputElement).checked)" />
    </label>
  </div>
  <div v-else-if="section === 'interface'" class="initial-fields">
    <label class="preference-row">
      <span>{{ t('Perfil da interface') }}<small>{{ t(preferences.interfaceProfile === 'beginner' ? 'Comandos com nomes e orientações para começar.' : 'Ferramentas compactas para quem já conhece o editor.') }}</small></span>
      <select class="sc-select" :value="preferences.interfaceProfile"
        @change="preferences = changeInterfaceProfile(preferences, ($event.target as HTMLSelectElement).value === 'advanced' ? 'advanced' : 'beginner')">
        <option value="beginner">{{ t('Iniciante') }}</option>
        <option value="advanced">{{ t('Avançado') }}</option>
      </select>
    </label>
    <div class="preference-row">
      <span>{{ t('Tema') }}</span>
      <div class="sc-seg" role="group" :aria-label="t('Tema')">
        <button v-for="(label, id) in themes" :key="id" :aria-pressed="theme === id"
          @click="emit('theme', id)">{{ t(label) }}</button>
      </div>
    </div>
  </div>
  <div v-else-if="section === 'startup'" class="initial-fields">
    <label class="preference-row">
      <span>{{ t('Começar com') }}<small>{{ t('Quando nenhum arquivo é aberto.') }}</small></span>
      <select class="sc-select" :value="preferences.start"
        @change="set({ start: ($event.target as HTMLSelectElement).value as Preferences['start'] })">
        <option v-for="(label, id) in startScreens" :key="id" :value="id">{{ t(label) }}</option>
      </select>
    </label>
    <label class="preference-row">
      <span>{{ t('Vista inicial') }}</span>
      <select class="sc-select" :value="preferences.view"
        @change="set({ view: ($event.target as HTMLSelectElement).value as Preferences['view'] })">
        <option v-for="(label, id) in startViews" :key="id" :value="id">{{ t(label) }}</option>
      </select>
    </label>
  </div>
  <label v-else-if="section === 'sound'" class="preference-row">
    <span>{{ t('Ouvir a nota ao editar') }}<small>{{ t('Ao selecionar ou inserir uma nota ou mudar a altura.') }}</small></span>
    <input type="checkbox" name="audition" :checked="preferences.audition"
      @change="set({ audition: ($event.target as HTMLInputElement).checked })" />
  </label>
  <div v-else-if="section === 'folder'" class="initial-fields">
    <div class="preference-row">
      <span>{{ t('Pasta do Notker') }}<small>{{ t('Pasta sugerida ao salvar novas partituras e projetos.') }}</small></span>
      <div class="folder-choice">
        <span class="folder-path" data-score-folder :title="preferences.scoreFolder || defaultFolder">{{ preferences.scoreFolder || defaultFolder || t('Documentos/Notker') }}</span>
        <div class="folder-actions">
          <button type="button" class="sc-btn sc-btn--elevated" data-choose-score-folder :disabled="folderPending" @click="chooseFolder">{{ t('Escolher pasta…') }}</button>
          <button v-if="preferences.scoreFolder" type="button" class="sc-btn" data-reset-score-folder :disabled="folderPending" @click="set({ scoreFolder: '' }); folderError = false">{{ t('Usar pasta padrão') }}</button>
        </div>
      </div>
    </div>
    <small v-if="folderError" role="alert">{{ t('Não foi possível selecionar a pasta.') }}</small>
  </div>
  <div v-else class="editable-exports">
    <div class="export-copy">
      <strong>{{ t('Quer reabrir seus PDFs e imagens para continuar editando?') }}</strong>
      <p>{{ t('Guarde a partitura editável dentro dos próprios arquivos PDF, PNG e SVG. Assim, você pode abri-los no Notker e continuar de onde parou, sem precisar transcrever tudo de novo.') }}</p>
    </div>
    <div class="sc-seg export-choice" role="group" :aria-label="t('Guardar a partitura editável')">
      <button :aria-pressed="preferences.embedSource" data-embed-source="true" @click="set({ embedSource: true })">{{ t('Sim, guardar') }}</button>
      <button :aria-pressed="!preferences.embedSource" data-embed-source="false" @click="set({ embedSource: false })">{{ t('Não, só exportar') }}</button>
    </div>
    <small>{{ t('Quem receber o arquivo também poderá acessar o código da partitura e seus comentários.') }}</small>
  </div>
</template>

<style scoped>
.initial-fields { display: grid; gap: 16px; min-width: 0; }
.preference-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 34px; flex-wrap: wrap; }
.preference-row span { min-width: 0; flex: 1 1 145px; }
.preference-row small { display: block; color: var(--ink-muted); font-size: 12px; line-height: 1.4; margin-top: 3px; }
.preference-row .sc-select, .preference-row .sc-input { width: 210px; max-width: 48%; flex-shrink: 0; }
.preference-row .sc-seg { flex-shrink: 1; max-width: 100%; flex-wrap: wrap; justify-content: flex-end; }
.folder-choice { display: grid; gap: 6px; min-width: 0; max-width: 60%; }
.folder-path { overflow-wrap: anywhere; font-size: 13px; text-align: right; }
.folder-actions { display: flex; flex-wrap: wrap; gap: 6px; justify-content: flex-end; }
.editable-exports { display: grid; gap: 12px; min-width: 0; }
.export-copy { display: grid; gap: 5px; }
.export-copy strong { font-weight: 600; }
.export-copy p { margin: 0; color: var(--ink-soft); line-height: 1.45; }
.export-choice { justify-self: start; max-width: 100%; flex-wrap: wrap; }
.editable-exports small { color: var(--ink-muted); font-size: 12px; line-height: 1.4; }
@media (max-width: 560px) {
  .preference-row { flex-wrap: wrap; }
  .preference-row .sc-select, .preference-row .sc-input { max-width: 100%; width: auto; }
}
</style>
