<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { runAction, searchActions, type Menu, type MenuAction } from './actions'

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
  if (!action || action.disabled) return
  emit('close')
  // A ação precisa encontrar a interface já liberada pela busca.
  await nextTick()
  runAction(action)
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
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')">
    <section v-dialog class="palette sc-menu" role="dialog" aria-modal="true" :aria-label="translate('Buscar ações')" @keydown="key">
      <input
        ref="input"
        class="sc-input"
        v-model="query"
        role="combobox"
        aria-expanded="true"
        aria-controls="actions-found"
        :aria-label="translate('Buscar ações')"
        :placeholder="translate('O que você quer fazer?')"
        autocomplete="off"
      />
      <div id="actions-found" ref="list" role="listbox">
        <button
          v-for="(item, i) in found"
          class="sc-menu__item"
          :key="item.action.id"
          role="option"
          tabindex="-1"
          :aria-selected="i === active"
          :aria-disabled="!!item.action.disabled"
          :title="item.action.disabled ? (item.action.disabledReason ?? translate('Indisponível agora')) : undefined"
          :aria-description="item.action.disabled ? item.action.disabledReason : undefined"
          @pointermove="active = i"
          @click="run(item.action)"
        >
          <small>{{ item.menu }}</small>
          <span>{{ item.action.label }}</span>
          <kbd class="sc-menu__kbd" v-if="item.action.shortcut">{{ item.action.shortcut }}</kbd>
        </button>
        <p v-if="!found.length" class="sc-empty">{{ translate('Nenhuma ação com esse nome. Tente outra palavra ou veja Ajuda › Como fazer.') }}</p>
      </div>
    </section>
  </div>
</template>

<style scoped>
[aria-disabled='true'] {
  opacity: 0.5;
}
.overlay {
  z-index: 10;
  padding-top: 12vh;
}
.palette {
  width: min(560px, 92vw);
  padding: 0;
  overflow: hidden;
}
.palette > input {
  display: block;
  width: calc(100% - 20px);
  margin: 10px 10px 5px;
  font-size: 15px;
}
#actions-found {
  max-height: 52vh;
  overflow: auto;
  padding: 5px 10px 10px;
}
.sc-menu__item {
  grid-template-columns: 62px 1fr auto;
  height: auto;
  min-height: 30px;
  padding-left: 10px;
}
/* A seleção é uma só: a do teclado, que o ponteiro também move. */
.sc-menu__item:hover {
  background: transparent;
  color: var(--ink);
}
.sc-menu__item:hover .sc-menu__kbd {
  color: var(--ink-muted);
}
.sc-menu__item[aria-selected='true'] {
  background: var(--rubric);
  color: var(--on-rubric);
}
.sc-menu__item[aria-selected='true'] :is(small, .sc-menu__kbd) {
  color: inherit;
}
small {
  color: var(--ink-muted);
}
</style>
