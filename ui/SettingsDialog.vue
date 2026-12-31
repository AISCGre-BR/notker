<script setup lang="ts">
import { t as translate } from './i18n'
import { onMounted, ref, watch } from 'vue'
import { Settings, PenLine, FileOutput, Palette, Keyboard, Database } from '@lucide/vue'
import ColorField from './ColorField.vue'
import PresetManager from './PresetManager.vue'
import ShortcutEditor from './ShortcutEditor.vue'
import type { Engraving } from './engraving'
import type { Preset } from './presets'
import { breakSides, clampTempo, type Preferences } from './preferences'
import type { Shortcuts } from './shortcuts'
import type { Theme } from './theme'
import InitialPreferences from './InitialPreferences.vue'

export type SettingsSection = 'general' | 'editing' | 'export' | 'styles' | 'shortcuts' | 'memory'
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
const sections = {
  general: { label: 'Geral', icon: Settings },
  editing: { label: 'Edição e som', icon: PenLine },
  export: { label: 'Exportação', icon: FileOutput },
  styles: { label: 'Estilos', icon: Palette },
  shortcuts: { label: 'Atalhos', icon: Keyboard },
  memory: { label: 'Memória do Notker', icon: Database },
} as const
const section = ref(props.section)
const dialog = ref<HTMLElement>()
const content = ref<HTMLElement>()
onMounted(() => dialog.value?.focus())

/** Não tem volta: o primeiro clique só mostra o que será apagado. */
const resetting = ref(false)
const chants = ref(false)
watch(section, () => {
  resetting.value = false
  content.value?.scrollTo(0, 0)
})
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
  <div class="overlay sc-backdrop settings-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <section
      ref="dialog"
      tabindex="-1"
      class="sc-dialog settings-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-title"
    >
      <h2 id="settings-title" class="sc-dialog__title">{{ translate('Configurações') }}</h2>
      <div class="settings-layout">
        <nav class="settings-nav" :aria-label="translate('Configurações')">
          <button v-for="(item, id) in sections" :key="id" class="sc-btn nav-item"
            :data-settings-section="id" :aria-current="section === id ? 'page' : undefined" @click="section = id">
            <component :is="item.icon" /><span>{{ translate(item.label) }}</span>
          </button>
        </nav>
        <div ref="content" class="settings-content">
          <h2 class="section-title">{{ translate(sections[section].label) }}</h2>
          <div v-if="section === 'general'" class="settings-fields">
            <h3>{{ translate('Interface') }}</h3>
            <InitialPreferences v-model="preferences" section="interface" :theme="theme" @theme="emit('theme', $event)" />
            <div class="row">
              <span>{{ translate('Aparência da partitura') }}<small>{{ translate('Fontes, cores, espaços e NABC, ao lado da pauta.') }}</small></span>
              <button
                class="sc-btn sc-btn--elevated"
                :disabled="!score"
                :title="score ? undefined : translate('Abra uma partitura para ver o efeito')"
                @click="emit('appearance')"
              >{{ translate('Abrir painel') }}</button>
            </div>
            <h3>{{ translate('Ao abrir o Notker') }}</h3>
            <InitialPreferences v-model="preferences" section="startup" :theme="theme" />
            <label class="row">
              <span>{{ translate('Verificar atualizações automaticamente') }}<small>{{ translate('Consulta as versões públicas sem interromper a edição.') }}</small></span>
              <input name="check-updates" type="checkbox" :checked="preferences.checkUpdates" @change="set({ checkUpdates: ($event.target as HTMLInputElement).checked })" />
            </label>
            <h3>{{ translate('Salvamento') }}</h3>
            <label class="row">
              <span>{{ translate('Salvamento automático') }}<small>{{ translate('Grava arquivos já salvos após 5 segundos sem alterações. Se houver um conflito, pede que você salve manualmente.') }}</small></span>
              <input name="auto-save" type="checkbox" :checked="preferences.autoSave" @change="set({ autoSave: ($event.target as HTMLInputElement).checked })" />
            </label>
          </div>
          <div v-else-if="section === 'editing'" class="settings-fields">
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
            <h3>{{ translate('Som') }}</h3>
            <InitialPreferences v-model="preferences" section="sound" :theme="theme" />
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
          </div>
          <div v-else-if="section === 'export'" class="settings-fields">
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
            <InitialPreferences v-model="preferences" section="export" :theme="theme" />
          </div>
          <div v-else-if="section === 'memory'" class="settings-fields">
            <div v-if="!resetting" class="row">
              <span
                >{{ translate('Voltar ao estado de fábrica') }}<small
                  >{{ translate('Como na primeira vez que o app foi aberto, com a configuração inicial.') }}</small
                ></span
              >
              <button class="sc-btn sc-btn--elevated" @click="resetting = true">{{ translate('Apagar memória…') }}</button>
            </div>
            <div v-else class="reset" role="alertdialog" :aria-label="translate('Apagar a memória do Notker?')">
              <strong>{{ translate('Apagar a memória do Notker?') }}</strong>
              <p>
                {{ translate('Saem as configurações, os atalhos, os estilos e as cores salvos, os últimos arquivos abertos, as últimas buscas e a cópia de recuperação. Não há como desfazer. Os seus arquivos de partitura continuam onde estão.') }}
              </p>
              <label
                ><input v-model="chants" type="checkbox" /> {{ translate('Apagar também a base do GregoBase, que será baixada de novo na próxima busca') }}</label
              >
              <div class="reset-actions">
                <button class="sc-btn sc-btn--elevated" @click="resetting = false">{{ translate('Cancelar') }}</button>
                <button class="sc-btn sc-btn--filled" @click="emit('reset', chants)">
                  {{ translate('Apagar e reiniciar') }}
                </button>
              </div>
            </div>
          </div>
          <div v-else-if="section === 'styles'" class="settings-fields">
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
          <div v-else class="settings-fields">
            <ShortcutEditor v-model="shortcuts" />
          </div>
        </div>
      </div>
      <div class="sc-dialog__actions">
        <small class="hint saved">{{ translate('As mudanças valem na hora e ficam neste computador.') }}</small>
        <button class="sc-btn sc-btn--filled" @click="emit('close')">{{ translate('Fechar') }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.settings-backdrop { padding: 24px 16px; align-content: center; }
.settings-dialog { width: min(870px, 100%); height: min(680px, calc(100vh - 48px)); max-height: calc(100vh - 48px); outline: none; padding: 24px 24px 18px; gap: 18px; }
.settings-layout { display: grid; grid-template-columns: 180px minmax(0, 1fr); flex: 1; min-height: 0; gap: 24px; }
.settings-nav { display: flex; flex-direction: column; gap: 5px; border-right: 1px solid var(--rule-soft); padding: 4px 12px 4px 0; overflow-y: auto; }
.nav-item { justify-content: flex-start; text-align: left; min-height: 40px; padding: 9px 10px; gap: 10px; height: auto; }
.nav-item span { white-space: normal; overflow-wrap: anywhere; }
.nav-item[aria-current="page"] { color: var(--rubric); background: var(--rubric-wash); font-weight: 600; }
.settings-content { min-width: 0; min-height: 0; overflow: auto; padding: 0 10px 12px 4px; }
.section-title { font-size: 20px; line-height: 1.3; font-weight: 600; margin: 0 0 20px; }
.settings-fields { display: grid; gap: 16px; }
h3 { margin: 8px 0 -4px; color: var(--ink-soft); font-size: 13px; font-weight: 600; line-height: 1.3; }
h3:first-child { margin-top: 0; }
h3:not(:first-child) { border-top: 1px solid var(--rule-soft); padding-top: 18px; }
.row { display: flex; align-items: center; justify-content: space-between; gap: 18px; min-height: 34px; }
.row > span { min-width: 0; }
.row small { display: block; color: var(--ink-muted); font-size: 12px; line-height: 1.45; margin-top: 3px; }
.row .sc-select, .author-input { width: 210px; max-width: 48%; flex-shrink: 0; }
.tempo-input { width: 80px; }
.reset { display: grid; gap: 12px; padding: 16px; border: 1px solid var(--rubric); border-radius: var(--radius-md); }
.reset p { margin: 0; line-height: 1.45; }
.reset-actions { display: flex; justify-content: flex-end; flex-wrap: wrap; gap: 8px; }
.sc-dialog__actions { flex: none; border-top: 1px solid var(--rule-soft); padding-top: 14px; }
.saved { margin-right: auto; align-self: center; }
@media (max-width: 690px) {
  .settings-dialog { padding: 16px; gap: 10px; }
  .settings-layout { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr); gap: 12px; }
  .settings-nav { flex-direction: row; flex-wrap: wrap; border-right: 0; border-bottom: 1px solid var(--rule-soft); padding: 0 0 8px; overflow: visible; }
  .nav-item { min-height: 32px; padding: 7px 9px; gap: 6px; }
  .settings-content { padding: 0 6px 8px; }
}
@media (max-width: 450px) { .row { flex-wrap: wrap; gap: 8px; } .row .sc-select, .author-input { max-width: 100%; width: auto; } }
</style>
