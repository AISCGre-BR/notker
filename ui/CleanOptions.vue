<script setup lang="ts">
import { cleanKeys, cleanLabels, type Clean, type CleanKey } from './clean'
const options = defineModel<Clean>({ required: true })
const groups: { name: string; keys: CleanKey[] }[] = [
  { name: 'Sinais rítmicos', keys: ['episemas', 'ictus', 'moras', 'heights'] },
  { name: 'Na letra', keys: ['repeats', 'stars'] },
]
function set(keys: CleanKey[], value: boolean) {
  options.value = { ...options.value, ...Object.fromEntries(keys.map((key) => [key, value])) }
}
const rhythmic: CleanKey[] = ['episemas', 'ictus', 'moras']
</script>

<template>
  <div class="options">
    <fieldset v-for="group in groups" :key="group.name">
      <legend>{{ group.name }}</legend>
      <label v-for="key in group.keys" :key="key" class="check">
        <input
          type="checkbox"
          :checked="options[key] || (key === 'heights' && options.episemas)"
          :disabled="key === 'heights' && options.episemas"
          @change="set([key], ($event.target as HTMLInputElement).checked)"
        />
        <span>{{ cleanLabels[key][0] }}<small v-if="cleanLabels[key][1]">{{ cleanLabels[key][1] }}</small></span>
      </label>
    </fieldset>
    <div class="quick">
      <button type="button" class="sc-btn sc-btn--elevated" @click="set(rhythmic, true)">
        Como na edição Vaticana
      </button>
      <button type="button" class="sc-btn" @click="set(cleanKeys, false)">Desmarcar tudo</button>
    </div>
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
