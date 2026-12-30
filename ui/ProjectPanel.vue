<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, ref, watch } from 'vue'
import type { Score } from './model'
const props = defineProps<{
  groups: [string, number][]
  scores: Score[]
  piece: number
  disabled: boolean
}>()
const emit = defineEmits<{
  change: [op: Record<string, unknown>, focus?: number]
  select: [index: number]
  import: [group: number]
  print: [indices: number[]]
  export: []
}>()
const groups = computed(() => {
  let start = 0
  return props.groups.map(([name, count], group) => {
    const entry = { name, group, indices: Array.from({ length: count }, (_, i) => start + i) }
    start += count
    return { ...entry, after: start }
  })
})
const edit = ref<{ group: number; index?: number; name: string }>()
const drag = ref<{ group: number; index?: number }>()
const newGroup = ref('')
watch(
  () => props.groups,
  () => {
    edit.value = undefined
    drag.value = undefined
  },
)
function addGroup() {
  if (props.disabled || !newGroup.value.trim()) return
  emit('change', { type: 'addGroup', name: newGroup.value })
  newGroup.value = ''
}
function startDrag(event: DragEvent, group: number, index?: number) {
  drag.value = { group, index }
  event.dataTransfer?.setData('text/plain', index === undefined ? 'group' : 'chant')
}
function rename(group: number, index?: number, name = '') {
  edit.value = { group, index, name }
}
function finish() {
  if (!edit.value || props.disabled) return
  const { group, index, name } = edit.value
  if (name.trim())
    emit(
      'change',
      index === undefined
        ? { type: 'renameGroup', group, name }
        : { type: 'renameChant', group, index, name },
    )
  edit.value = undefined
}
function drop(group: number, position: number) {
  const source = drag.value
  drag.value = undefined
  if (!source || props.disabled) return
  // Siga o canto selecionado durante uma reordenação.
  const order = groups.value.map((g) => [...g.indices])
  let operation: Record<string, unknown>
  if (source.index === undefined) {
    if (source.group === group) return
    const [moved] = order.splice(source.group, 1)
    order.splice(group, 0, moved)
    operation = { type: 'moveGroup', group: source.group, target: group }
  } else {
    const [moved] = order[source.group].splice(source.index, 1)
    const destination = group === source.group && source.index < position ? position - 1 : position
    order[group].splice(destination, 0, moved)
    operation = { type: 'move', group: source.group, index: source.index, target: group, position }
  }
  emit('change', operation, order.flat().indexOf(props.piece))
}
</script>
<template>
  <aside
    class="sc-panel project-tree"
    :aria-busy="disabled"
    :inert="disabled"
    :aria-label="translate('Projeto')"
  >
    <h2 class="sc-panel__title">{{ translate('Projeto') }}</h2>
    <div class="project-actions">
      <button
        :disabled="disabled"
        @click="
          emit(
            'print',
            scores.map((_, i) => i),
          )
        "
      >
        {{ translate('PDF do projeto') }}
      </button>
      <button :disabled="disabled" @click="emit('export')">{{ translate('Exportar GABC') }}</button>
    </div>
    <form class="project-actions" @submit.prevent="addGroup">
      <input
        v-model="newGroup"
        :disabled="disabled"
        :placeholder="translate('Novo grupo')"
        :aria-label="translate('Nome do grupo')"
      />
      <button :disabled="disabled || !newGroup.trim()" type="submit">+</button>
    </form>
    <div class="project-scroll" @keydown.esc.stop="edit = undefined">
      <section
        v-for="g in groups"
        :key="g.group"
        @dragover.prevent
        @drop.prevent="drop(g.group, g.indices.length)"
      >
        <div
          class="project-group"
          :draggable="!disabled"
          @dragstart="startDrag($event, g.group)"
          @dragend="drag = undefined"
        >
          <form v-if="edit?.group === g.group && edit.index === undefined" @submit.prevent="finish">
            <input
              v-model="edit.name"
              :disabled="disabled"
              :aria-label="translate('Renomear grupo')"
            /><button :disabled="disabled">OK</button>
          </form>
          <strong
            v-else
            :title="g.name"
            @dblclick="!disabled && rename(g.group, undefined, g.name)"
            >{{ g.name }}</strong
          >
          <button
            :disabled="disabled"
            :title="translate('Renomear grupo')"
            @click="rename(g.group, undefined, g.name)"
          >
            ✎
          </button>
          <button
            :disabled="disabled"
            :title="translate('Duplicar grupo')"
            @click="
              emit(
                'change',
                { type: 'duplicateGroup', group: g.group },
                piece >= g.after ? piece + g.indices.length : piece,
              )
            "
          >
            ⧉
          </button>
          <button
            :disabled="disabled || !g.indices.length"
            :title="translate('PDF do grupo')"
            @click="emit('print', g.indices)"
          >
            PDF
          </button>
          <button
            v-if="!g.indices.length"
            :disabled="disabled"
            :title="translate('Excluir grupo vazio')"
            @click="emit('change', { type: 'removeGroup', group: g.group })"
          >
            ×
          </button>
        </div>
        <div
          v-for="(i, j) in g.indices"
          :key="i"
          class="project-chant"
          :class="{ active: piece === i }"
          :draggable="!disabled"
          @dragstart.stop="startDrag($event, g.group, j)"
          @dragend="drag = undefined"
          @dragover.prevent
          @drop.stop.prevent="drop(g.group, j)"
        >
          <form v-if="edit?.group === g.group && edit.index === j" @submit.prevent="finish">
            <input
              v-model="edit.name"
              :disabled="disabled"
              :aria-label="translate('Renomear canto')"
            /><button :disabled="disabled">OK</button>
          </form>
          <button
            v-else
            class="chant-title"
            :title="scores[i]?.title"
            :disabled="disabled"
            @click="emit('select', i)"
            @dblclick="rename(g.group, j, scores[i].title)"
          >
            {{ scores[i]?.title || translate('Sem título') }}
          </button>
          <button
            :disabled="disabled"
            :title="translate('Renomear canto')"
            @click="rename(g.group, j, scores[i].title)"
          >
            ✎
          </button>
          <button
            :disabled="disabled"
            :title="translate('Duplicar canto')"
            @click="emit('change', { type: 'duplicate', group: g.group, index: j }, i + 1)"
          >
            ⧉
          </button>
          <button
            :disabled="disabled || scores.length === 1"
            :title="translate('Excluir canto')"
            @click="
              emit(
                'change',
                { type: 'remove', group: g.group, index: j },
                i < piece ? piece - 1 : piece,
              )
            "
          >
            ×
          </button>
        </div>
        <div class="project-actions">
          <button
            :disabled="disabled"
            @click="emit('change', { type: 'addChant', group: g.group }, g.after)"
          >
            {{ translate('+ Canto') }}
          </button>
          <button :disabled="disabled" @click="emit('import', g.group)">
            {{ translate('Importar…') }}
          </button>
        </div>
      </section>
    </div>
  </aside>
</template>
<style scoped>
.project-tree {
  flex: 0 0 242px;
  margin: 12px 0 12px 12px;
  padding: 9px;
  gap: 7px;
  min-height: 0;
  overflow: hidden;
}
.project-scroll {
  overflow: auto;
}
.project-group,
.project-chant,
.project-actions,
form {
  display: flex;
  align-items: center;
  gap: 3px;
}
.project-actions input,
form input {
  min-width: 0;
  width: 100%;
  flex: 1;
}
.project-group {
  padding: 5px 0;
  border-top: 1px solid var(--rule-soft);
}
.project-group strong,
.chant-title {
  flex: 1;
  min-width: 0;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.project-chant {
  padding-left: 8px;
}
.project-chant.active {
  background: var(--rubric-wash);
}
button {
  font-size: 12px;
  padding: 4px;
  flex-shrink: 0;
}
</style>
