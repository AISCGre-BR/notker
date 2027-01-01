<script setup lang="ts">
import { t as translate } from './i18n'
// A fusão e o espaço até a nota seguinte. No GABC, ocupam o mesmo lugar: um exclui o outro.
import { ref } from 'vue'
import type { Note, Operation } from './model'
const props = defineProps<{
  note: Note
  /** A nota seguinte da mesma sílaba. */
  next?: Note
  open: boolean
}>()
const emit = defineEmits<{ change: [op: Operation]; toggle: [] }>()
const fused = props.next?.onset === 'Fused'
const raw = props.note.extras?.find((t) => /^[!\/ ]/.test(t)) ?? ''
// A fusão só substitui os espaços simples.
const canFuse = ['', '!', '/', '//'].includes(raw)
const factorMatch = /^!?\/\[(.+)\]$/.exec(raw)
const space = ref(factorMatch ? 'factor' : raw.startsWith('!') ? raw.slice(1) || '!' : raw)
const nonbreaking = ref(raw.startsWith('!') && raw !== '!')
const factor = ref(factorMatch ? Number(factorMatch[1]) : 1)
function apply() {
  const value = space.value === 'factor' ? '/[' + factor.value + ']' : space.value
  emit('change', {
    type: 'noteExtra',
    index: props.note.index,
    kind: 'space',
    value: value && value !== '!' && nonbreaking.value ? '!' + value : value,
  })
}
/** O fator espera o número e o botão. As outras escolhas valem na hora. */
function choose(event: Event) {
  space.value = (event.target as HTMLSelectElement).value
  if (space.value !== 'factor') apply()
}
function toggleBreak(event: Event) {
  nonbreaking.value = (event.target as HTMLInputElement).checked
  if (space.value !== 'factor') apply()
}
</script>
<template>
  <details :open="open">
    <summary @click.prevent="emit('toggle')">
      {{ translate('Espaço até a próxima nota') }}<small v-if="fused || raw">{{ fused ? 'fundidas' : 'em uso' }}</small>
    </summary>
    <button
      v-if="next"
      :aria-pressed="fused"
      :disabled="!fused && !canFuse"
      @click="
        emit('change', { type: 'boundary', index: note.index, sign: fused ? '' : '@' })
      "
    >
      {{ translate('Fundir com a próxima nota') }}
    </button>
    <template v-if="!fused">
      <select :value="space" :aria-label="translate('Tipo de espaço')" @change="choose">
        <option value="">{{ translate('Automático') }}</option>
        <option value="!">{{ translate('Nenhum (!)') }}</option>
        <option value="/0">{{ translate('Meio (/0)') }}</option>
        <option value="/!">{{ translate('Pequeno, no mesmo neuma (/!)') }}</option>
        <option value="/">{{ translate('Pequeno (/)') }}</option>
        <option value="//">{{ translate('Médio (//)') }}</option>
        <option value=" ">{{ translate('Grande') }}</option>
        <option value="factor">{{ translate('Personalizado…') }}</option>
      </select>
      <div v-if="space === 'factor'" class="line">
        <label
          >{{ translate('Fator') }}
          <input
            v-model.number="factor"
            type="number"
            min="-10"
            max="10"
            step=".1"
            :aria-label="translate('Fator do espaço')" /></label
        ><button :disabled="!Number.isFinite(factor)" @click="apply">{{ translate('Aplicar') }}</button>
      </div>
      <label v-if="space && space !== '!'"
        ><input type="checkbox" :checked="nonbreaking" @change="toggleBreak" /> {{ translate('Não quebrar a linha aqui') }}</label
      >
    </template>
  </details>
</template>
<style scoped>
details {
  display: grid;
  gap: 6px;
  border-top: 1px solid var(--rule-soft);
}
summary {
  margin: 0;
}
summary small {
  margin-left: 8px;
  font-weight: 400;
}
select,
button {
  width: 100%;
  margin: 2px 0;
}
.line {
  display: flex;
  gap: 6px;
  align-items: center;
}
.line button {
  width: auto;
}
input[type='number'] {
  width: 64px;
}
</style>
