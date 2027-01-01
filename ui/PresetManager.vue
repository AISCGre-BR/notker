<script setup lang="ts">
import { t as translate } from './i18n'
// Aba Estilos das Configurações: o estilo geral e a lista dos que têm nome.
import { nextTick, ref } from 'vue'
import { Check, Pencil, Trash2 } from '@lucide/vue'
import EngravingPanel from './EngravingPanel.vue'
import PresetPicker from './PresetPicker.vue'
import type { Engraving } from './engraving'
import { nameError, sameStyle, type Preset } from './presets'
const props = defineProps<{ presets: Preset[]; own: boolean }>()
const style = defineModel<Engraving>({ required: true })
const emit = defineEmits<{
  choose: [preset: Preset]
  save: [name: string]
  rename: [old: string, name: string]
  remove: [name: string]
}>()
const editing = ref<string>()
const removing = ref<string>()
const name = ref('')
const error = ref('')
const field = ref<HTMLInputElement[]>()
async function edit(preset: Preset) {
  editing.value = name.value = preset.name
  removing.value = undefined
  error.value = ''
  await nextTick()
  field.value?.[0]?.select()
}
function rename() {
  error.value = nameError(props.presets, name.value, editing.value)
  if (error.value || !editing.value) return
  emit('rename', editing.value, name.value)
  editing.value = undefined
}
</script>

<template>
  <div class="dense manager">
    <h3>{{ translate('Estilo geral') }}</h3>
    <p>{{ translate('Vale para todas as partituras que não guardam um estilo próprio.') }}</p>
    <p v-if="own" class="sc-note">
      {{ translate('A partitura aberta tem estilo próprio. Para mudá-la, use a aba Aparência do painel lateral.') }}
    </p>
    <PresetPicker
      :label="translate('Estilo geral')"
      :style="style"
      :presets="presets"
      @choose="emit('choose', $event)"
      @save="emit('save', $event)"
    />
    <h3>{{ translate('Meus estilos') }}</h3>
    <p v-if="!presets.length">
      {{ translate('Nenhum ainda. Ajuste a aparência e use “Salvar como novo…” para criar o primeiro.') }}
    </p>
    <ul v-else>
      <li v-for="preset in presets" :key="preset.name">
        <form v-if="editing === preset.name" @submit.prevent="rename" @keydown.esc.stop="editing = undefined">
          <input ref="field" v-model="name" :aria-label="translate('Novo nome do estilo')" />
          <button type="submit" class="sc-btn sc-btn--filled">{{ translate('Renomear') }}</button>
        </form>
        <template v-else-if="removing === preset.name">
          <span>{{ translate('Excluir “') }}{{ preset.name }}”?</span>
          <button type="button" class="sc-btn sc-btn--danger" @click="emit('remove', preset.name)">
            {{ translate('Excluir') }}
          </button>
          <button type="button" class="sc-btn" @click="removing = undefined">{{ translate('Manter') }}</button>
        </template>
        <template v-else>
          <span>{{ preset.name }}<Check v-if="sameStyle(style, preset)" :aria-label="translate('em uso')" /></span>
          <button type="button" class="sc-btn" @click="emit('choose', preset)">{{ translate('Usar') }}</button>
          <button
            type="button"
            class="sc-btn sc-btn--icon"
            :aria-label="translate('Renomear ') + preset.name"
            :title="translate('Renomear')"
            @click="edit(preset)"
          >
            <Pencil />
          </button>
          <button
            type="button"
            class="sc-btn sc-btn--icon"
            :aria-label="translate('Excluir ') + preset.name"
            :title="translate('Excluir')"
            @click="removing = preset.name"
          >
            <Trash2 />
          </button>
        </template>
      </li>
    </ul>
    <p v-if="error" class="alert" role="alert">{{ error }}</p>
    <details>
      <summary>{{ translate('Ajustar o estilo geral') }}</summary>
      <EngravingPanel v-model="style" />
    </details>
  </div>
</template>

<style scoped>
.manager {
  display: grid;
  gap: 8px;
}
h3 {
  margin: 8px 0 -4px;
  color: var(--ink-soft);
  font-size: 13px;
  font-weight: 600;
}
p {
  margin: 0;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}
ul {
  margin: 0;
  padding: 0;
  list-style: none;
}
li,
form {
  display: flex;
  flex: 1;
  align-items: center;
  gap: 6px;
  min-height: 34px;
}
li > span {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-right: auto;
}
form input {
  flex: 1;
}
</style>
