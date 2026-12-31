<script setup lang="ts">
import { computed, ref } from 'vue'
import { X } from '@lucide/vue'
import { t } from './i18n'
import type { Menu } from './actions'
import { shortcutDefaults, shortcutCatalog, shortcutChord, shortcutError, type Shortcuts } from './shortcuts'

const props = defineProps<{ menus: Menu[] }>()
const shortcuts = defineModel<Shortcuts>({ required: true })
const query = ref('')
const error = ref('')
const catalog = computed(() => shortcutCatalog(props.menus, query.value))
function reset() {
  shortcuts.value = { ...shortcutDefaults }
  error.value = ''
}
function clear(id: string) {
  shortcuts.value = { ...shortcuts.value, [id]: '' }
  error.value = ''
}
function capture(id: string, event: KeyboardEvent) {
  if (event.key === 'Tab' || event.key === 'Escape' || event.isComposing) return
  event.preventDefault()
  event.stopPropagation()
  const chord = shortcutChord(event)
  if (!chord) return
  const problem = shortcutError(shortcuts.value, id, chord)
  error.value = problem ? t(problem) : ''
  if (!problem) shortcuts.value = { ...shortcuts.value, [id]: chord }
}
</script>
<template>
  <small>{{ t('Selecione um campo e pressione a nova combinação. Teclas simples não interferem na digitação de texto ou GABC.') }}</small>
  <input class="sc-input" v-model="query" :placeholder="t('Buscar ações…')" :aria-label="t('Buscar ações…')" />
  <p v-if="error" class="alert" role="alert">{{ error }}</p>
  <p v-if="!catalog.length">{{ t('Nenhuma ação encontrada.') }}</p>
  <section v-for="menu in catalog" :key="menu.label" class="shortcut-group">
    <h3>{{ menu.label }}</h3>
    <div v-for="action in menu.actions" :key="action.id" class="shortcut-row">
      <label :for="'shortcut-' + action.id">{{ action.label }}</label>
      <input :id="'shortcut-' + action.id" :data-shortcut-id="action.id" class="sc-input" :value="shortcuts[action.id] ?? ''"
        :placeholder="t('Sem atalho')" readonly @keydown="capture(action.id, $event)" />
      <button class="sc-btn sc-btn--icon" :disabled="!shortcuts[action.id]" :aria-label="t('Remover atalho') + ' · ' + action.label"
        :title="t('Remover atalho')" @click="clear(action.id)"><X :size="14" /></button>
    </div>
  </section>
  <button class="sc-btn sc-btn--elevated reset" type="button" @click="reset">
    {{ t('Restaurar atalhos padrão') }}
  </button>
</template>
<style scoped>
.shortcut-group { display: grid; gap: 5px; }
.shortcut-row { display: grid; grid-template-columns: minmax(0, 1fr) minmax(100px, 135px) 32px; align-items: center; gap: 8px; }
.shortcut-row label { overflow-wrap: anywhere; }
.shortcut-row input { min-width: 0; }
.reset { justify-self: start; }
</style>
