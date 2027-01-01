<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, nextTick, ref } from 'vue'
import { ChevronDown, Search } from '@lucide/vue'
import { fold } from './actions'
import { textFonts } from './fonts'
const props = defineProps<{ font: string; installed: string[]; label: string; disabled?: boolean }>()
const emit = defineEmits<{ pick: [name: string] }>()
const open = ref(false)
const query = ref('')
const active = ref(0)
const box = ref<HTMLElement>()
const field = ref<HTMLInputElement>()
const limit = 200
const all = computed(() => {
  const system = [...new Set([...props.installed, props.font])]
    .filter((name) => !textFonts.includes(name))
    .sort((a, b) => a.localeCompare(b))
  return [...textFonts.map((name) => ({ name, own: true })), ...system.map((name) => ({ name, own: false }))]
})
const matches = computed(() => {
  const words = fold(query.value).split(/\s+/).filter(Boolean)
  return all.value.filter(({ name }) => words.every((word) => fold(name).includes(word)))
})
const shown = computed(() => matches.value.slice(0, limit))
async function toggle() {
  open.value = !open.value
  if (!open.value) return
  query.value = ''
  active.value = Math.max(0, shown.value.findIndex((f) => f.name === props.font))
  await nextTick()
  field.value?.focus()
  reveal()
}
function reveal() {
  box.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' })
}
function pick(name?: string) {
  if (!name) return
  open.value = false
  if (name !== props.font) emit('pick', name)
}
async function key(event: KeyboardEvent) {
  if (event.key === 'Escape') open.value = false
  else if (event.key === 'Enter') pick(shown.value[active.value]?.name)
  else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    const count = shown.value.length || 1
    active.value = (active.value + (event.key === 'ArrowDown' ? 1 : -1) + count) % count
    await nextTick()
    reveal()
  } else return
  event.preventDefault()
  event.stopPropagation()
}
</script>

<template>
  <button
    type="button"
    class="current"
    :aria-expanded="open"
    aria-haspopup="listbox"
    :aria-label="label + ': ' + font"
    :disabled="disabled"
    @click="toggle"
  >
    <span :style="{ fontFamily: '\'' + font + '\'' }">{{ font }}</span><ChevronDown />
  </button>
  <div v-if="open" ref="box" class="list" @keydown="key">
    <label>
      <Search /><input
        ref="field"
        v-model="query"
        :placeholder="translate('Buscar fonte')"
        :aria-label="translate('Buscar ') + label.toLowerCase()"
        role="combobox"
        aria-expanded="true"
        spellcheck="false"
        @input="active = 0"
      />
    </label>
    <div class="options" role="listbox" :aria-label="label">
      <template v-for="(item, i) in shown" :key="item.name">
        <small v-if="!i || shown[i - 1].own !== item.own">{{ item.own ? 'Do Notker' : 'Do sistema' }}</small>
        <button
          type="button"
          role="option"
          tabindex="-1"
          :class="{ chosen: item.name === font }"
          :aria-selected="i === active"
          :style="{ fontFamily: '\'' + item.name + '\'' }"
          :title="item.name"
          @click="pick(item.name)"
        >
          {{ item.name }}
        </button>
      </template>
      <small v-if="!shown.length">{{ translate('Nenhuma fonte encontrada.') }}</small>
      <small v-else-if="matches.length > limit">{{ translate('Refine a busca para ver as demais.') }}</small>
    </div>
  </div>
</template>

<style scoped>
.current {
  flex: 1;
  justify-content: space-between !important;
  overflow: hidden;
}
.current span {
  overflow: hidden;
  font-size: 14px;
  line-height: 18px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.list {
  flex: 1 0 100%;
  margin-top: 6px;
  padding: 6px;
  border: 1px solid var(--rule);
  border-radius: var(--radius-md);
  background: var(--surface-high);
}
label {
  position: relative;
  display: block;
}
label svg {
  position: absolute;
  top: 6px;
  left: 8px;
  color: var(--ink-muted);
}
label input {
  width: 100%;
  padding-left: 30px !important;
}
.options {
  display: grid;
  max-height: 220px;
  margin-top: 6px;
  overflow: auto;
}
.options button {
  justify-content: flex-start;
  background: transparent;
  box-shadow: none;
  font-size: 15px;
  line-height: 20px;
  overflow: hidden;
  white-space: nowrap;
}
.options button[aria-selected='true'] {
  background: var(--lapis-wash);
}
.options .chosen {
  color: var(--rubric-soft);
}
small {
  padding: 4px 8px 2px;
}
</style>
