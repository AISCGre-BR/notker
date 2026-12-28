<script setup lang="ts">
import { ref } from 'vue'
import type { Note, Operation } from './model'
import { choralSign } from './noteExtras'
const props = defineProps<{ note: Note; group: number; open: boolean }>()
const emit = defineEmits<{ change: [op: Operation]; toggle: [] }>()
const choral = ref(choralSign(props.note))
const nabc = ref(props.note.extras?.find((t) => t.startsWith('[cn:'))?.slice(4, -1) ?? '')
const currentLedger = props.note.extras?.find((t) => /^\[(oll|ull):[^{}]+\]$/.test(t)) ?? ''
const parsed = /^\[(oll|ull):([^;]+);([^\]]+)\]$/.exec(currentLedger)
const side = ref(parsed?.[1] ?? 'oll')
const left = ref(parsed?.[2] === '1' ? 1 : parseFloat(parsed?.[2] ?? '0'))
const right = ref(parseFloat(parsed?.[3] ?? '2'))
const lineBreak = ref('z+')
const used = !!(choral.value || nabc.value || currentLedger)
function update(kind: 'choral' | 'nabcChoral' | 'ledger', value: string) {
  emit('change', { type: 'noteExtra', index: props.note.index, kind, value })
}
function insertBreak() {
  emit('change', {
    type: 'sign',
    group: props.group,
    anchor: props.note.index,
    after: true,
    sign: lineBreak.value,
  })
}
</script>
<template>
  <details :open="open">
    <summary @click.prevent="emit('toggle')">
      Gravura avançada<small v-if="used">em uso</small>
    </summary>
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
    <h4>Custos na quebra de linha</h4>
    <div class="line">
      <select v-model="lineBreak" aria-label="Quebra e custos">
        <option value="z+">Esticada, com custos</option>
        <option value="z-">Esticada, sem custos</option>
        <option value="Z+">Sem esticar, com custos</option>
        <option value="Z-">Sem esticar, sem custos</option></select
      ><button @click="insertBreak">Inserir</button>
    </div>
    <small>A quebra só pode ficar entre sílabas.</small>
  </details>
</template>
<style scoped>
details {
  display: grid;
  gap: 6px;
}
summary {
  margin: 0;
}
summary small {
  margin-left: 8px;
  font-weight: 400;
}
.line {
  display: flex;
  gap: 6px;
  align-items: center;
}
input,
select,
button {
  margin: 2px 0;
}
input:not([type='checkbox']) {
  width: 100%;
}
select {
  width: 100%;
}
</style>
