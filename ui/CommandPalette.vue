<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { searchActions, type Menu, type MenuAction } from './actions'

const props = defineProps<{ menus: Menu[] }>()
const emit = defineEmits<{ close: [] }>()
const query = ref('')
const active = ref(0)
const input = ref<HTMLInputElement>()
const list = ref<HTMLElement>()
const found = computed(() => searchActions(props.menus, query.value))
watch(query, () => (active.value = 0))
onMounted(() => input.value?.focus())

async function move(step: number) {
  const count = found.value.length
  if (!count) return
  active.value = (active.value + step + count) % count
  await nextTick()
  list.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' })
}
async function run(action?: MenuAction) {
  if (!action) return
  emit('close')
  // A ação precisa encontrar a interface já liberada pela busca.
  await nextTick()
  action.run()
}
function key(event: KeyboardEvent) {
  if (event.isComposing) return
  if (event.key === 'Escape') emit('close')
  else if (event.key === 'ArrowDown') void move(1)
  else if (event.key === 'ArrowUp') void move(-1)
  else if (event.key === 'Enter') void run(found.value[active.value]?.action)
  else if (event.key !== 'Tab') return
  event.preventDefault()
  event.stopPropagation()
}
</script>

<template>
  <div class="palette-back" @pointerdown.self="emit('close')">
    <section role="dialog" aria-modal="true" aria-label="Buscar ações" @keydown="key">
      <input
        ref="input"
        v-model="query"
        role="combobox"
        aria-expanded="true"
        aria-controls="actions-found"
        aria-label="Buscar ações"
        placeholder="O que você quer fazer?"
        autocomplete="off"
      />
      <div id="actions-found" ref="list" role="listbox">
        <button
          v-for="(item, i) in found"
          :key="item.menu + item.action.label"
          role="option"
          tabindex="-1"
          :aria-selected="i === active"
          @pointermove="active = i"
          @click="run(item.action)"
        >
          <small>{{ item.menu }}</small>
          <span>{{ item.action.label }}</span>
          <kbd v-if="item.action.shortcut">{{ item.action.shortcut }}</kbd>
        </button>
        <p v-if="!found.length">Nenhuma ação disponível com esse nome.</p>
      </div>
    </section>
  </div>
</template>

<style scoped>
.palette-back {
  position: fixed;
  inset: 0;
  z-index: 10;
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding-top: 12vh;
  background: #0006;
}
section {
  width: min(560px, 92vw);
  background: #292c32;
  border: 1px solid #51545c;
  border-radius: 10px;
  box-shadow: 0 12px 40px #0008;
  overflow: hidden;
}
input {
  width: 100%;
  padding: 12px 16px;
  font-size: 15px;
  border: none;
  outline: none;
  background: #202227;
}
#actions-found {
  max-height: 52vh;
  overflow: auto;
  padding: 5px;
}
button {
  width: 100%;
  min-height: 32px;
  padding: 0 10px;
  gap: 10px;
  justify-content: flex-start;
}
button[aria-selected='true'] {
  background: #354965;
}
small {
  width: 62px;
  text-align: left;
  color: #9aa1ae;
}
kbd {
  margin-left: auto;
  font: inherit;
  font-size: 11px;
  color: #9aa1ae;
}
p {
  margin: 10px;
  color: #bfc3cc;
}
</style>
