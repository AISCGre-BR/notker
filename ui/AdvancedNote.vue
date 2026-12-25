<script setup lang="ts">
import { ref } from 'vue'
import type { Note, Operation } from './model'
import { choralSign } from './noteExtras'
const props = defineProps<{ note: Note }>()
const emit = defineEmits<{ change: [op: Operation] }>()
const choral = ref(choralSign(props.note))
const nabc = ref(props.note.extras?.find((t) => t.startsWith('[cn:'))?.slice(4, -1) ?? '')
const currentLedger = props.note.extras?.find((t) => /^\[(oll|ull):[^{}]+\]$/.test(t)) ?? ''
const parsed = /^\[(oll|ull):([^;]+);([^\]]+)\]$/.exec(currentLedger)
const side = ref(parsed?.[1] ?? 'oll')
const left = ref(parsed?.[2] === '1' ? 1 : parseFloat(parsed?.[2] ?? '0'))
const right = ref(parseFloat(parsed?.[3] ?? '2'))
const rawSpace = props.note.extras?.find((t) => /^[!\/ ]/.test(t)) ?? ''
const factorMatch = /^!?\/\[(.+)\]$/.exec(rawSpace)
const space = ref(
  factorMatch ? 'factor' : rawSpace.startsWith('!') ? rawSpace.slice(1) || '!' : rawSpace,
)
const nonbreaking = ref(rawSpace.startsWith('!') && rawSpace !== '!')
const factor = ref(factorMatch ? Number(factorMatch[1]) : 1)
function update(kind: 'choral' | 'nabcChoral' | 'ledger' | 'space', value: string) {
  emit('change', { type: 'noteExtra', index: props.note.index, kind, value })
}
function applySpace() {
  const raw = space.value === 'factor' ? '/[' + factor.value + ']' : space.value
  update('space', raw && raw !== '!' && nonbreaking.value ? '!' + raw : raw)
}
</script>
<template>
  <details>
    <summary>Gravura avançada</summary>
    <h4>Sinal coral</h4>
    <div class="line">
      <input v-model="choral" aria-label="Sinal coral" placeholder="Texto junto à nota" /><button
        @click="update('choral', choral ? '[cs:' + choral + ']' : '')"
      >
        Aplicar
      </button>
    </div>
    <h4>Sinal coral NABC (São Galo)</h4>
    <div class="line">
      <input v-model="nabc" aria-label="Sinal coral NABC" placeholder="vi, pe…" /><button
        @click="update('nabcChoral', nabc ? '[cn:' + nabc + ']' : '')"
      >
        Aplicar
      </button>
    </div>
    <h4>Linha suplementar fixa</h4>
    <select v-model="side" aria-label="Posição da linha">
      <option value="oll">Acima</option>
      <option value="ull">Abaixo</option>
    </select>
    <div class="line">
      <label>Esq. mm <input v-model.number="left" type="number" min="0" max="30" step=".1" /></label
      ><label
        >Dir. mm <input v-model.number="right" type="number" min="0" max="30" step=".1"
      /></label>
    </div>
    <div class="line">
      <button @click="update('ledger', '[' + side + ':' + left + 'mm;' + right + 'mm]')">
        Aplicar</button
      ><button :disabled="!currentLedger" @click="update('ledger', '')">Remover</button>
    </div>
    <h4>Espaço após a nota</h4>
    <select v-model="space" aria-label="Tipo de espaço">
      <option value="">Sem espaço explícito</option>
      <option value="!">Zero (!)</option>
      <option value="/0">Meio (/0)</option>
      <option value="/!">Pequeno interno (/!)</option>
      <option value="/">Pequeno (/)</option>
      <option value="//">Médio (//)</option>
      <option value=" ">Grande</option>
      <option value="factor">Fator personalizado</option>
    </select>
    <label v-if="space === 'factor'"
      >Fator <input v-model.number="factor" type="number" min="-10" max="10" step=".1"
    /></label>
    <label><input v-model="nonbreaking" type="checkbox" />Sem quebra</label>
    <button @click="applySpace">Aplicar espaço</button>
  </details>
</template>
<style scoped>
details {
  display: grid;
  gap: 6px;
}
summary {
  cursor: pointer;
  color: #a9c6e9;
  font-weight: 600;
  padding: 6px 0;
}
h4 {
  margin: 6px 0 1px;
  font-size: 12px;
  color: #a9c6e9;
}
.line {
  display: flex;
  gap: 4px;
  align-items: center;
}
input,
select,
button {
  margin: 2px 0;
  padding: 6px;
  background: #373d46;
  color: #fff;
  border: 1px solid transparent;
  border-radius: 4px;
  min-width: 0;
}
input:not([type='checkbox']) {
  width: 100%;
}
select {
  width: 100%;
}
</style>
