<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { Check } from '@lucide/vue'
import type { Menu, MenuAction } from './actions'

const props = defineProps<{ menus: Menu[] }>()
const open = ref<number>()
const root = ref<HTMLElement>()

const items = () =>
  Array.from(root.value?.querySelectorAll<HTMLButtonElement>('.drop button:enabled') ?? [])
async function show(index: number, focus = false) {
  open.value = (index + props.menus.length) % props.menus.length
  if (!focus) return
  await nextTick()
  items()[0]?.focus()
}
function run(action: MenuAction) {
  open.value = undefined
  action.run()
}
function outside(event: PointerEvent) {
  if (!root.value?.contains(event.target as Node)) open.value = undefined
}
// Com um menu aberto, as teclas pertencem a ele e não chegam à pauta.
function key(event: KeyboardEvent) {
  const index = open.value
  if (index === undefined) return
  event.stopPropagation()
  if (event.key === 'Escape' || event.key === 'Tab') {
    open.value = undefined
  } else if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
    void show(index + (event.key === 'ArrowLeft' ? -1 : 1), true)
  } else if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
    const all = items()
    const at = all.indexOf(document.activeElement as HTMLButtonElement)
    const step = event.key === 'ArrowUp' ? -1 : 1
    all[at < 0 ? (step > 0 ? 0 : all.length - 1) : (at + step + all.length) % all.length]?.focus()
  } else return
  event.preventDefault()
}
function listen(on: boolean) {
  const method = on ? 'addEventListener' : 'removeEventListener'
  window[method]('keydown', key as EventListener, true)
  window[method]('pointerdown', outside as EventListener, true)
}
watch(
  () => open.value !== undefined,
  (value) => listen(value),
)
onBeforeUnmount(() => open.value !== undefined && listen(false))
</script>

<template>
  <div ref="root" class="menubar" role="menubar">
    <div v-for="(menu, i) in menus" :key="menu.label">
      <button
        class="title"
        role="menuitem"
        aria-haspopup="menu"
        :aria-expanded="open === i"
        @click="open === i ? (open = undefined) : show(i, $event.detail === 0)"
        @pointerenter="open !== undefined && show(i)"
      >
        {{ menu.label }}
      </button>
      <div v-if="open === i" class="drop" role="menu" :aria-label="menu.label">
        <template v-for="action in menu.actions" :key="action.label">
          <hr v-if="action.separator" />
          <button
            :role="action.checked === undefined ? 'menuitem' : 'menuitemcheckbox'"
            :aria-checked="action.checked"
            :disabled="action.disabled"
            @click="run(action)"
          >
            <span class="mark"><Check v-if="action.checked" :size="14" /></span>
            <span>{{ action.label }}</span>
            <kbd v-if="action.shortcut">{{ action.shortcut }}</kbd>
          </button>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.menubar {
  display: flex;
}
.menubar > div {
  position: relative;
}
.title {
  height: 30px;
  padding: 0 8px;
}
.title[aria-expanded='true'] {
  background: #414650;
}
.drop {
  position: absolute;
  z-index: 8;
  top: 34px;
  left: 0;
  display: flex;
  flex-direction: column;
  width: 330px;
  max-height: calc(100vh - 70px);
  overflow: auto;
  padding: 5px;
  background: #34373e;
  border: 1px solid #51545c;
  border-radius: 7px;
  box-shadow: 0 6px 20px #0006;
}
.drop button {
  flex: none;
  min-height: 28px;
  padding: 0 10px 0 4px;
  gap: 7px;
  justify-content: flex-start;
}
.drop button:focus-visible {
  background: #ffffff18;
}
.mark {
  width: 16px;
  display: flex;
}
kbd {
  margin-left: auto;
  padding-left: 24px;
  font: inherit;
  font-size: 11px;
  color: #9aa1ae;
}
hr {
  width: calc(100% - 8px);
  border: none;
  border-top: 1px solid #51545c;
  margin: 5px 4px;
}
</style>
