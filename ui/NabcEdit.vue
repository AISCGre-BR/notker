<script setup lang="ts">
import { t } from './i18n'
// A transcrição do neuma antigo escolhido, ou da nota atual, na aba NABC.
import { computed, onBeforeUnmount, ref, watchEffect } from 'vue'
import NabcEditor from './NabcEditor.vue'
import type { Engraving } from './engraving'
import { plainText, type ContextTarget, type Operation, type Range, type Score } from './model'
const props = defineProps<{
  target: ContextTarget
  engraving: Engraving
  score: Score
  /** O trecho que o usuário selecionou continua à vista. */
  range?: Range
  busy: boolean
}>()
const emit = defineEmits<{ change: [op: Operation]; highlight: [range?: Range] }>()
const group = props.score.groups[props.target.group]
const index = props.target.index ?? group.symbols.find((s) => s.kind === 'note')?.index ?? -1
const segment = ref(
  props.target.nabc?.segment ??
    Math.max(
      0,
      group.segments?.findIndex((s) => s.first <= index && index < s.first + s.count) ?? 0,
    ),
)
const marked = computed(() => {
  const s = group.segments?.[segment.value]
  return s?.count ? { first: s.first, last: s.first + s.count - 1 } : undefined
})
watchEffect(() => emit('highlight', props.range ? undefined : marked.value))
onBeforeUnmount(() => emit('highlight'))
</script>

<template>
  <section class="edit dense" :aria-label="t('Editar NABC')">
    <strong>{{ plainText(group.lyric) || t('Sílaba ') + (target.group + 1) }}</strong>
    <fieldset :disabled="busy">
      <NabcEditor
        v-model:segment="segment"
        :group="group"
        :score="score"
        :target="target"
        :engraving="engraving"
        @change="emit('change', $event)"
      />
    </fieldset>
  </section>
</template>

<style scoped>
.edit {
  padding: 4px 14px 18px;
}
strong {
  display: block;
  overflow: hidden;
  margin-bottom: 8px;
  font: 500 16px/22px var(--font-serif);
  text-overflow: ellipsis;
  white-space: nowrap;
}
fieldset {
  min-width: 0;
  margin: 0;
  padding: 0;
  border: 0;
}
</style>
