<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { Check } from '@lucide/vue'
import { runAction, type Menu, type MenuAction } from './actions'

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
  runAction(action)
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
        class="sc-menubar__top"
        role="menuitem"
        aria-haspopup="menu"
        :aria-expanded="open === i"
        @click="open === i ? (open = undefined) : show(i, $event.detail === 0)"
        @pointerenter="open !== undefined && show(i)"
      >
        {{ menu.label }}
      </button>
      <div v-if="open === i" class="drop sc-menu" role="menu" :aria-label="menu.label">
        <template v-for="action in menu.actions.filter((a) => !a.searchOnly)" :key="action.id">
          <div v-if="action.separator" class="sc-menu__sep" role="separator" />
          <div v-if="action.heading" class="heading" role="presentation">{{ action.heading }}</div>
          <button
            class="sc-menu__item"
            :role="action.checked === undefined ? 'menuitem' : 'menuitemcheckbox'"
            :aria-checked="action.checked"
            :disabled="action.disabled"
            :title="action.disabled ? action.disabledReason : undefined"
            :aria-description="action.disabled ? action.disabledReason : undefined"
            @click="run(action)"
          >
            <span class="sc-menu__check"><Check v-if="action.checked" /></span>
            <span>{{ action.label }}</span>
            <kbd class="sc-menu__kbd" v-if="action.shortcut">{{ action.shortcut }}</kbd>
          </button>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.menubar {
  display: flex;
  gap: 2px;
}
.menubar > div {
  position: relative;
}
.drop {
  position: absolute;
  z-index: 8;
  top: 26px;
  left: 0;
  width: 330px;
  max-height: calc(100vh - 50px);
  overflow: auto;
}
.sc-menu__item {
  height: auto;
  min-height: 28px;
}
.heading {
  padding: 4px 8px 4px 32px;
  color: var(--ink-muted);
  font-size: 12px;
}
.sc-menu__check {
  display: flex;
}
</style>
