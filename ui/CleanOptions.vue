<script setup lang="ts">
import { t as translate } from './i18n'
import { cleanLabels, cleanNothing, type Clean, type CleanKey } from './clean'
const options = defineModel<Clean>({ required: true })
const groups: { name: string; keys: CleanKey[] }[] = [
  { name: 'Sinais rítmicos', keys: ['episemas', 'ictus', 'moras', 'heights'] },
  { name: 'Na letra', keys: ['repeats', 'stars'] },
]
function set(keys: CleanKey[], value: boolean) {
  options.value = { ...options.value, ...Object.fromEntries(keys.map((key) => [key, value])) }
}
function setBreaks(event: Event) {
  const { value } = event.target as HTMLSelectElement
  options.value = { ...options.value, breaks: value === 'z' || value === 'Z' ? value : null }
}
const rhythmic: CleanKey[] = ['episemas', 'ictus', 'moras']
</script>

<template>
  <div class="options">
    <div class="quick">
      <button type="button" class="sc-btn sc-btn--elevated" @click="set(rhythmic, true)">
        {{ translate('Como na edição Vaticana') }}
      </button>
      <button type="button" class="sc-btn" @click="options = cleanNothing()">{{ translate('Desmarcar tudo') }}</button>
    </div>
    <fieldset v-for="group in groups" :key="group.name">
      <legend>{{ translate(group.name) }}</legend>
      <label v-for="key in group.keys" :key="key" class="check">
        <input
          type="checkbox"
          :checked="options[key] || (key === 'heights' && options.episemas)"
          :disabled="key === 'heights' && options.episemas"
          @change="set([key], ($event.target as HTMLInputElement).checked)"
        />
        <span>
          {{ translate(cleanLabels[key][0]) }}
          <small v-if="cleanLabels[key][1]">{{ translate(cleanLabels[key][1]) }}</small>
        </span>
      </label>
    </fieldset>
    <label class="breaks">
      <span>{{ translate('Depois das barras duplas') }}</span>
      <select class="sc-select" :value="options.breaks ?? ''" @change="setBreaks">
        <option value="">{{ translate('Não mudar') }}</option>
        <option value="Z">{{ translate('Quebrar a linha sem esticar') }}</option>
        <option value="z">{{ translate('Quebrar a linha e esticar') }}</option>
      </select>
    </label>
  </div>
</template>

<style scoped>
.options {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px 20px;
}
fieldset {
  display: grid;
  align-content: start;
  gap: 6px;
  min-width: 0;
  margin: 0;
  padding: 0;
  border: 0;
}
fieldset:first-of-type {
  grid-row: span 2;
}
.breaks {
  display: grid;
  align-content: start;
  justify-items: start;
  gap: 6px;
}
.breaks span,
legend {
  padding: 0 0 4px;
  color: var(--ink-soft);
  font-size: 13px;
  font-weight: 600;
}
.check {
  display: flex;
  align-items: baseline;
  gap: 8px;
  font-size: 13px;
}
small {
  display: block;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}
.quick {
  display: flex;
  grid-column: 1 / -1;
  gap: 6px;
}
</style>
