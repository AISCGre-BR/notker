<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, onMounted, ref } from 'vue'
import { bareLyric, withLyric } from './textInk'
import { pitchNames, type Group, type Operation } from './model'
const props = defineProps<{
  group: Group
  groupIndex: number
  /** A nota selecionada, se for desta sílaba, sugere onde dividir. */
  selected: number
  busy: boolean
  notice: string
}>()
const emit = defineEmits<{ close: []; apply: [op: Operation] }>()
const notes = props.group.symbols.filter((s) => s.kind === 'note')
const split = ref(
  Math.max(
    1,
    notes.findIndex((n) => n.index === props.selected),
  ),
)
const left = ref(bareLyric(props.group.lyric))
const right = ref('')
const ready = computed(() => !!left.value.trim() && !!right.value.trim())
const field = ref<HTMLInputElement>()
onMounted(() => field.value?.focus())
function apply() {
  if (!ready.value) return
  emit('apply', {
    type: 'split',
    group: props.groupIndex,
    index: notes[split.value].index,
    left: withLyric(props.group.lyric, left.value),
    right: right.value,
  })
}
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form v-dialog
      class="sc-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="split-title"
      @submit.prevent="apply"
    >
      <h2 id="split-title" class="sc-dialog__title">{{ translate('Dividir sílaba') }}</h2>
      <div class="dialog-body dense">
        <label
          >{{ translate('Primeira sílaba') }} <input ref="field" v-model="left" :aria-label="translate('Primeira sílaba')"
        /></label>
        <label>{{ translate('Segunda sílaba') }} <input v-model="right" :aria-label="translate('Segunda sílaba')" /></label>
        <label
          >{{ translate('A segunda começa na') }}
          <select v-model.number="split" :aria-label="translate('Dividir antes da nota')">
            <option v-for="(n, i) in notes.slice(1)" :key="n.index" :value="i + 1">
              {{ i + 2 }}{{ translate('ª nota ·') }} {{ pitchNames[n.pitch ?? ''] || n.position }}
            </option>
          </select></label
        >
      </div>
      <p v-if="notice" class="alert" role="alert">{{ notice }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn sc-btn--elevated" type="button" @click="emit('close')">{{ translate('Cancelar') }}</button>
        <button class="sc-btn sc-btn--filled" type="submit" :disabled="busy || !ready">{{ translate('Dividir') }}</button>
      </div>
    </form>
  </div>
</template>

<style scoped>
label {
  display: grid;
  gap: 4px;
  margin-bottom: 10px;
}
</style>
