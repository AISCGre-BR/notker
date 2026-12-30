<script setup lang="ts">
import { language,t as translate } from './i18n'
import { onMounted, ref } from 'vue'
import ColorField from './ColorField.vue'
import PresetManager from './PresetManager.vue'
import ShortcutEditor from './ShortcutEditor.vue'
import type { Engraving } from './engraving'
import type { Preset } from './presets'
import { changeInterfaceProfile, breakSides, clampTempo, startScreens, startViews, type Preferences } from './preferences'
import type { Shortcuts } from './shortcuts'
import { themes, type Theme } from './theme'

export type SettingsSection = 'general' | 'styles' | 'shortcuts'
const props = defineProps<{
  section: SettingsSection
  theme: Theme
  score: boolean
  presets: Preset[]
  /** A partitura aberta guarda o próprio estilo. */
  own: boolean
}>()
const emit = defineEmits<{
  close: []
  theme: [value: Theme]
  appearance: []
  choosePreset: [preset: Preset]
  savePreset: [name: string]
  renamePreset: [old: string, name: string]
  removePreset: [name: string]
  /** Apaga a memória do app; com `chants`, também a cópia do GregoBase. */
  reset: [chants: boolean]
}>()
const style = defineModel<Engraving>('style', { required: true })
const preferences = defineModel<Preferences>('preferences', { required: true })
const shortcuts = defineModel<Shortcuts>('shortcuts', { required: true })
const sections = { general: 'Geral', styles: 'Estilos', shortcuts: 'Atalhos' } as const
const section = ref(props.section)
const dialog = ref<HTMLElement>()
onMounted(() => dialog.value?.focus())

/** Não tem volta: o primeiro clique só mostra o que será apagado. */
const resetting = ref(false)
const chants = ref(false)
function set(change: Partial<Preferences>) {
  preferences.value = { ...preferences.value, ...change }
}
function setTempo(event: Event) {
  const input = event.target as HTMLInputElement
  const tempo = clampTempo(Number(input.value))
  input.value = String(tempo)
  set({ tempo })
}
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <section
      ref="dialog"
      tabindex="-1"
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-title"
    >
      <h2 id="settings-title" class="sc-dialog__title">{{ translate('Configurações') }}</h2>
      <div class="sc-seg tabs">
        <button
          v-for="(label, id) in sections"
          :key="id"
          :aria-pressed="section === id"
          @click="section = id"
        >
          {{ translate(label) }}
        </button>
      </div>
      <div v-if="section === 'general'" class="dialog-body">
        <h3>{{ translate('Interface') }}</h3>
        <label class="row">
          <span>{{ translate('Perfil da interface') }}</span>
          <select class="sc-select" :value="preferences.interfaceProfile"
            @change="preferences = changeInterfaceProfile(preferences, ($event.target as HTMLSelectElement).value === 'advanced' ? 'advanced' : 'beginner')">
            <option value="beginner">{{ translate('Iniciante') }}</option>
            <option value="advanced">{{ translate('Avançado') }}</option>
          </select>
        </label>
        <label class="row">
          <span>{{ translate('Idioma') }}</span>
          <select class="sc-select" v-model="language">
            <option value="pt-BR">Português (Brasil)</option>
            <option value="en">English</option>
            <option value="it">Italiano</option>
          </select>
        </label>
        <div class="row">
          <span>{{ translate('Tema') }}</span>
          <div class="sc-seg" role="group" :aria-label="translate('Tema')">
            <button
              v-for="(label, id) in themes"
              :key="id"
              :aria-pressed="theme === id"
              @click="emit('theme', id)"
            >
              {{ translate(label) }}
            </button>
          </div>
        </div>
        <div class="row">
          <span>{{ translate('Aparência da partitura') }}<small>{{ translate('Fontes, cores, espaços e NABC, ao lado da pauta.') }}</small></span>
          <button
            class="sc-btn sc-btn--elevated"
            :disabled="!score"
            :title="score ? undefined : 'Abra uma partitura para ver o efeito'"
            @click="emit('appearance')"
          >{{ translate('Abrir painel') }}</button>
        </div>
        <h3>{{ translate('Escrita') }}</h3>
        <label class="row">
          <span
            >{{ translate('Quebra de linha ao clicar') }}<small
              >{{ translate('Perto de uma barra, a quebra fica sempre depois dela.') }}</small
            ></span
          >
          <select
            class="sc-select"
            :value="preferences.breakSide"
            @change="
              set({
                breakSide: ($event.target as HTMLSelectElement).value as Preferences['breakSide'],
              })
            "
          >
            <option v-for="(label, id) in breakSides" :key="id" :value="id">{{ translate(label) }}</option>
          </select>
        </label>
        <label class="row">
          <span
            >{{ translate('Ponto depois de ℣, ℟ e Ⱥ') }}<small
              >{{ translate('Ao inserir o símbolo na letra. O ponto recebe a mesma cor.') }}</small
            ></span
          >
          <input
            type="checkbox"
            :checked="preferences.symbolDot"
            @change="set({ symbolDot: ($event.target as HTMLInputElement).checked })"
          />
        </label>
        <label class="row">
          <span>{{ translate('Cor de ℣, ℟ e Ⱥ') }}<small>{{ translate('No estilo geral das partituras.') }}</small></span>
          <ColorField v-model="style.symbolColor" label="Cor de ℣, ℟ e Ⱥ" />
        </label>
        <h3>{{ translate('Arquivos exportados') }}</h3>
        <label class="row">
          <span
            >{{ translate('Autor') }}<small
              >{{ translate('Gravado nos metadados do PDF, PNG e SVG. Vazio, nenhum nome é gravado.') }}</small
            ></span
          >
          <input
            class="sc-input author-input"
            maxlength="180"
            :placeholder="translate('Opcional')"
            :value="preferences.author"
            @change="set({ author: ($event.target as HTMLInputElement).value.trim() })"
          />
        </label>
        <label class="row">
          <span
            >{{ translate('Incluir o GABC de origem') }}<small
              >Permite recuperar a partitura a partir do arquivo exportado. Quem o receber também terá o
              GABC, com os comentários.</small
            ></span
          >
          <input
            type="checkbox"
            :checked="preferences.embedSource"
            @change="set({ embedSource: ($event.target as HTMLInputElement).checked })"
          />
        </label>
        <h3>{{ translate('Ao abrir o Notker') }}</h3>
        <label class="row">
          <span>{{ translate('Vista inicial') }}</span>
          <select
            class="sc-select"
            :value="preferences.view"
            @change="set({ view: ($event.target as HTMLSelectElement).value as Preferences['view'] })"
          >
            <option v-for="(label, id) in startViews" :key="id" :value="id">{{ translate(label) }}</option>
          </select>
        </label>
        <label class="row">
          <span>{{ translate('Começar com') }}<small>{{ translate('Quando nenhum arquivo é aberto.') }}</small></span>
          <select
            class="sc-select"
            :value="preferences.start"
            @change="set({ start: ($event.target as HTMLSelectElement).value as Preferences['start'] })"
          >
            <option v-for="(label, id) in startScreens" :key="id" :value="id">{{ translate(label) }}</option>
          </select>
        </label>
        <h3>{{ translate('Som') }}</h3>
        <label class="row">
          <span>{{ translate('Ouvir a nota ao editar') }}<small>{{ translate('Ao inserir uma nota ou mudar a altura.') }}</small></span>
          <input
            type="checkbox"
            :checked="preferences.audition"
            @change="set({ audition: ($event.target as HTMLInputElement).checked })"
          />
        </label>
        <label class="row">
          <span>{{ translate('Andamento padrão, em BPM') }}</span>
          <input
            class="sc-input tempo-input"
            type="number"
            min="30"
            max="240"
            :value="preferences.tempo"
            @change="setTempo"
          />
        </label>
        <h3>{{ translate('Memória do Notker') }}</h3>
        <div v-if="!resetting" class="row">
          <span
            >{{ translate('Voltar ao estado de fábrica') }}<small
              >{{ translate('Como na primeira vez que o app foi aberto, com o convite para o tour.') }}</small
            ></span
          >
          <button class="sc-btn sc-btn--elevated" @click="resetting = true">{{ translate('Apagar memória…') }}</button>
        </div>
        <div v-else class="reset" role="alertdialog" :aria-label="translate('Apagar a memória do Notker?')">
          <strong>{{ translate('Apagar a memória do Notker?') }}</strong>
          <p>
            Saem as configurações, os atalhos, os estilos e as cores salvos, os últimos arquivos abertos,
            as últimas buscas e a cópia de recuperação. Não há como desfazer. Os seus arquivos de partitura continuam onde
            estão.
          </p>
          <label
            ><input v-model="chants" type="checkbox" /> Apagar também a base do GregoBase, que será
            baixada de novo na próxima busca</label
          >
          <div class="reset-actions">
            <button class="sc-btn sc-btn--elevated" @click="resetting = false">{{ translate('Cancelar') }}</button>
            <button class="sc-btn sc-btn--filled" @click="emit('reset', chants)">
              {{ translate('Apagar e reiniciar') }}
            </button>
          </div>
        </div>
      </div>
      <div v-else-if="section === 'styles'" class="dialog-body">
        <PresetManager
          v-model="style"
          :presets="presets"
          :own="own"
          @choose="emit('choosePreset', $event)"
          @save="emit('savePreset', $event)"
          @rename="(old, name) => emit('renamePreset', old, name)"
          @remove="emit('removePreset', $event)"
        />
      </div>
      <div v-else class="dialog-body">
        <ShortcutEditor v-model="shortcuts" />
      </div>
      <div class="sc-dialog__actions">
        <small class="hint saved">{{ translate('As mudanças valem na hora e ficam neste computador.') }}</small>
        <button class="sc-btn sc-btn--filled" @click="emit('close')">{{ translate('Fechar') }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.reset {
  display: grid;
  gap: 8px;
  padding: 12px;
  border: 1px solid var(--rubric);
  border-radius: var(--radius-sm);
}
.reset p {
  margin: 0;
}
.reset-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
.sc-dialog {
  outline: none;
}
.tabs {
  align-self: start;
}
h3 {
  margin: 8px 0 -4px;
  color: var(--ink-soft);
  font-size: 13px;
  font-weight: 600;
  line-height: 16px;
}
.row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  min-height: 32px;
}
.row small {
  display: block;
}
.row .sc-select {
  width: 210px;
}
.author-input {
  width: 210px;
}
.tempo-input {
  width: 80px;
}
.saved {
  margin-right: auto;
  align-self: center;
}
</style>
