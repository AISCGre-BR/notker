<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, ref, watch } from 'vue'
import {
  BookOpenCheck,
  ChevronRight,
  Copy,
  CornerDownLeft,
  FileCode,
  FileDown,
  Files,
  FolderPlus,
  ImagePlus,
  Music,
  Pencil,
  Plus,
  Printer,
  Trash2,
} from '@lucide/vue'
import type { Score } from './model'
const props = defineProps<{
  groups: [string, number][]
  scores: Score[]
  piece: number
  disabled: boolean
  /** Imagens do folheto: nome citado no HTML e bytes em data:. */
  assets: Record<string, string>
  /** Imagem aberta no centro. */
  shown?: string
  /** Arquivo aberto no editor; vazio quando a partitura está à vista. */
  file?: string
}>()
const emit = defineEmits<{
  change: [op: Record<string, unknown>, focus?: number]
  select: [index: number]
  addChant: [group: number]
  print: [indices: number[]]
  export: []
  open: [file: string]
  addImage: [file: File]
  removeImage: [name: string]
  insert: [index: number]
  insertImage: [name: string]
  showImage: [name: string]
}>()
function pickImage(event: Event) {
  const input = event.target as HTMLInputElement
  const image = input.files?.[0]
  input.value = ''
  if (image) emit('addImage', image)
}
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
/** Campo de nome da nova seção, aberto pelo botão. */
const naming = ref(false)
/** Com uma só seção, o cabeçalho não diz nada: os cantos aparecem direto. */
const single = computed(() => props.groups.length === 1)
const images = computed(() => Object.keys(props.assets))
/** Seções recolhidas, como nas paletas. */
const closed = ref<string[]>([])
const isOpen = (key: string) => !closed.value.includes(key)
function toggle(key: string) {
  closed.value = isOpen(key) ? [...closed.value, key] : closed.value.filter((k) => k !== key)
}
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
  naming.value = false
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
    <div class="project-scroll" @keydown.esc.stop="edit = undefined">
      <div class="tools">
        <button class="sc-btn sc-btn--elevated" :disabled="disabled"
          @click="emit('print', scores.map((_, i) => i))">
          <Printer />{{ translate('PDF do projeto') }}
        </button>
        <button class="sc-btn sc-btn--elevated" :disabled="disabled" @click="emit('export')">
          <FileDown />{{ translate('Exportar GABC') }}
        </button>
      </div>
      <section v-for="g in groups" :key="g.group" @dragover.prevent
        @drop.prevent="drop(g.group, g.indices.length)">
        <div v-if="!single" class="head" :draggable="!disabled" @dragstart="startDrag($event, g.group)"
          @dragend="drag = undefined">
          <form v-if="edit?.group === g.group && edit.index === undefined" class="inline" @submit.prevent="finish">
            <input v-model="edit.name" class="sc-input" :disabled="disabled"
              :aria-label="translate('Renomear seção')" />
            <button class="sc-btn" :disabled="disabled">OK</button>
          </form>
          <button v-else class="heading" :title="g.name" :aria-expanded="isOpen('g' + g.group)"
            @click="toggle('g' + g.group)" @dblclick="!disabled && rename(g.group, undefined, g.name)">
            <ChevronRight :class="{ expanded: isOpen('g' + g.group) }" /><Music class="icon" />
            <span>{{ g.name }}</span>
          </button>
          <div class="row-actions">
            <button class="sc-btn sc-btn--icon" :disabled="disabled" :title="translate('Renomear seção')"
              :aria-label="translate('Renomear seção')" @click="rename(g.group, undefined, g.name)">
              <Pencil />
            </button>
            <button class="sc-btn sc-btn--icon" :disabled="disabled" :title="translate('Duplicar seção')"
              :aria-label="translate('Duplicar seção')"
              @click="emit('change', { type: 'duplicateGroup', group: g.group }, piece >= g.after ? piece + g.indices.length : piece)">
              <Copy />
            </button>
            <button class="sc-btn sc-btn--icon" :disabled="disabled || !g.indices.length"
              :title="translate('PDF da seção')" :aria-label="translate('PDF da seção')"
              @click="emit('print', g.indices)">
              <BookOpenCheck />
            </button>
            <button v-if="!g.indices.length" class="sc-btn sc-btn--icon" :disabled="disabled"
              :title="translate('Excluir seção vazia')" :aria-label="translate('Excluir seção vazia')"
              @click="emit('change', { type: 'removeGroup', group: g.group })">
              <Trash2 />
            </button>
          </div>
        </div>
        <template v-if="single || isOpen('g' + g.group)">
          <div v-for="(i, j) in g.indices" :key="i" class="item"
            :class="{ active: !file && piece === i }" :draggable="!disabled"
            @dragstart.stop="startDrag($event, g.group, j)" @dragend="drag = undefined"
            @dragover.prevent @drop.stop.prevent="drop(g.group, j)">
            <form v-if="edit?.group === g.group && edit.index === j" class="inline" @submit.prevent="finish">
              <input v-model="edit.name" class="sc-input" :disabled="disabled"
                :aria-label="translate('Renomear canto')" />
              <button class="sc-btn" :disabled="disabled">OK</button>
            </form>
            <button v-else class="chant-title" :title="scores[i]?.title" :disabled="disabled"
              :aria-current="!file && piece === i ? 'true' : undefined"
              @click="emit('select', i)" @dblclick="rename(g.group, j, scores[i].title)">
              {{ scores[i]?.title || translate('Sem título') }}
            </button>
            <div class="row-actions">
              <button v-if="file === 'index.html'" class="sc-btn sc-btn--icon" :disabled="disabled"
                :title="translate('Inserir no folheto')" :aria-label="translate('Inserir no folheto')"
                @click="emit('insert', i)">
                <CornerDownLeft />
              </button>
              <button class="sc-btn sc-btn--icon" :disabled="disabled" :title="translate('Renomear canto')"
                :aria-label="translate('Renomear canto')" @click="rename(g.group, j, scores[i].title)">
                <Pencil />
              </button>
              <button class="sc-btn sc-btn--icon" :disabled="disabled" :title="translate('Duplicar canto')"
                :aria-label="translate('Duplicar canto')"
                @click="emit('change', { type: 'duplicate', group: g.group, index: j }, i + 1)">
                <Copy />
              </button>
              <button class="sc-btn sc-btn--icon" :disabled="disabled || scores.length === 1"
                :title="translate('Excluir canto')" :aria-label="translate('Excluir canto')"
                @click="emit('change', { type: 'remove', group: g.group, index: j }, i < piece ? piece - 1 : piece)">
                <Trash2 />
              </button>
            </div>
          </div>
          <button class="sc-btn add" :disabled="disabled" @click="emit('addChant', g.group)">
            <Plus />{{ translate('+ Canto').replace(/^\+\s*/, '') }}
          </button>
        </template>
      </section>
      <form v-if="naming" class="inline new-group" @submit.prevent="addGroup" @keydown.esc.stop="naming = false">
        <input v-model="newGroup" class="sc-input" :disabled="disabled" autofocus
          :placeholder="translate('Nome da seção')" :aria-label="translate('Nome da seção')" />
        <button class="sc-btn" type="submit" :disabled="disabled || !newGroup.trim()">OK</button>
      </form>
      <button v-else class="sc-btn add" :disabled="disabled" @click="naming = true">
        <FolderPlus />{{ translate('Nova seção') }}
      </button>
      <section :aria-label="translate('Arquivos do projeto')">
        <div class="head">
          <button class="heading" :aria-expanded="isOpen('files')" @click="toggle('files')">
            <ChevronRight :class="{ expanded: isOpen('files') }" /><Files class="icon" />
            <span>{{ translate('Arquivos do projeto') }}</span>
          </button>
        </div>
        <template v-if="isOpen('files')">
          <div v-for="name in ['index.html', 'style.css']" :key="name" class="item"
            :class="{ active: file === name }">
            <button class="chant-title" :disabled="disabled" :title="name" @click="emit('open', name)">
              <FileCode />{{ name }}
            </button>
          </div>
          <template v-for="name in images" :key="name">
            <div class="item" :class="{ active: shown === name }">
              <button class="chant-title" :title="name" :aria-pressed="shown === name"
                @click="emit('showImage', name)">
                <img class="thumb" :src="assets[name]" alt="" />{{ name }}
              </button>
              <div class="row-actions">
                <button v-if="file === 'index.html'" class="sc-btn sc-btn--icon" :disabled="disabled"
                  :title="translate('Inserir no folheto')" :aria-label="translate('Inserir no folheto')"
                  @click="emit('insertImage', name)">
                  <CornerDownLeft />
                </button>
                <button class="sc-btn sc-btn--icon" :disabled="disabled" :title="translate('Excluir imagem')"
                  :aria-label="translate('Excluir imagem')" @click="emit('removeImage', name)">
                  <Trash2 />
                </button>
              </div>
            </div>
          </template>
          <label class="item add-image">
            <span class="chant-title"><ImagePlus />{{ translate('Adicionar imagem…') }}</span>
            <input type="file" accept="image/png,image/jpeg" :disabled="disabled" @change="pickImage" />
          </label>
        </template>
      </section>
    </div>
  </aside>
</template>
<style scoped>
.project-tree {
  flex: 0 0 268px;
  margin: 12px 0 12px 12px;
  padding: 8px 0;
  gap: 4px;
  min-height: 0;
  overflow: hidden;
}
.project-tree > h2 { padding: 0 12px; }
.project-scroll { overflow: auto; min-height: 0; }
.tools { display: flex; flex-wrap: wrap; gap: 6px; margin: 4px 10px 8px; }
.tools button { flex: 1; font-size: 12px; }
.head, .item, .inline { display: flex; align-items: center; gap: 2px; }
.heading {
  flex: 1;
  min-width: 0;
  height: 32px;
  padding: 0 12px;
  color: var(--ink-soft);
  font-size: 13px;
  font-weight: 600;
  justify-content: flex-start;
  border-radius: 0;
}
.heading svg:first-child { color: var(--ink-muted); transition: transform var(--dur) var(--ease); }
.heading .expanded { transform: rotate(90deg); }
.heading span, .chant-title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.item { margin: 0 8px; padding-left: 16px; border-radius: 6px; }
.item:hover { background: var(--rubric-wash); }
.item.active { background: var(--rubric-wash); box-shadow: inset 0 0 0 1px var(--rubric); }
.chant-title {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
  height: 30px;
  padding: 0;
  justify-content: flex-start;
  background: none;
  box-shadow: none;
  font-size: 13px;
}
.chant-title svg { flex: none; width: 16px; color: var(--ink-muted); }
.row-actions { display: flex; flex: none; padding-right: 4px; }
.row-actions button { width: 26px; height: 26px; min-width: 0; padding: 0; }
.row-actions svg { width: 15px; height: 15px; }
.add { margin: 4px 10px 10px 24px; font-size: 12px; }
.add-image { cursor: pointer; color: var(--ink-soft); }
.add-image input { position: absolute; width: 1px; height: 1px; opacity: 0; }
.add-image:focus-within { box-shadow: 0 0 0 2px var(--focus); }
.thumb { width: 20px; height: 20px; flex: none; object-fit: cover; border-radius: 3px; }
.inline { flex: 1; min-width: 0; padding: 2px 10px; }
.inline input { flex: 1; min-width: 0; height: 30px; font-size: 13px; }
.new-group { margin: 0 0 8px; }
</style>
