<script setup lang="ts">
import { t as translate } from './i18n'
// A vista Texto: a letra, a tradução e o título ao lado da pauta. Tudo é gravado ao sair do campo.
import { computed, ref } from 'vue'
import HeadingFields from './HeadingFields.vue'
import SyllableField from './SyllableField.vue'
import type { HeaderChange } from './headings'
import { lyricSlots } from './lyrics'
import type { Score } from './model'
import { invalidSign, slots } from './translation'

const props = defineProps<{
  /** A peça como a folha a mostra, com o que está sendo escrito. */
  score: Score
  invalidLyric?: string
  disabled: boolean
  shortcut: (event: KeyboardEvent) => Promise<unknown> | undefined
}>()
const lyrics = defineModel<string>('lyrics', { required: true })
const translation = defineModel<string>('translation', { required: true })
const showTitle = defineModel<boolean>('showTitle', { required: true })
const emit = defineEmits<{
  caret: [group: number]
  save: []
  heading: [changes: HeaderChange[]]
  data: []
}>()
const lyricField = ref<InstanceType<typeof SyllableField>>()
const translationField = ref<InstanceType<typeof SyllableField>>()
const sung = computed(() => lyricSlots(props.score.groups))
const translated = computed(() => slots(props.score.groups))
defineExpose({
  focusLyric: (group: number) => lyricField.value?.focusGroup(group),
  focusTranslation: (group: number) => translationField.value?.focusGroup(group),
})
</script>

<template>
  <aside class="sc-panel text-panel" :aria-label="translate('Texto da peça')" data-tour="text">
    <section :aria-label="translate('Letra')">
      <h2>{{ translate('Letra') }}</h2>
      <SyllableField
        ref="lyricField"
        v-model="lyrics"
        name="Letra em sílabas"
        placeholder="Ky-ri-e e-le-i-son"
        :slots="sung"
        :invalid="invalidLyric"
        excess-note="a pauta tem lugar para"
        left-note="lugar(es) sem letra"
        :disabled="disabled"
        :shortcut="shortcut"
        @caret="emit('caret', $event)"
        @save="emit('save')"
      />
    </section>
    <section :aria-label="translate('Tradução')">
      <h2>{{ translate('Tradução') }}</h2>
      <SyllableField
        ref="translationField"
        v-model="translation"
        name="Tradução em sílabas"
        :placeholder="translate('Se-nhor, ten-de pi-e-da-de de nós')"
        :slots="translated"
        :invalid="invalidSign(translation)"
        excess-note="a letra tem"
        left-note="ainda sem tradução"
        :disabled="disabled"
        :shortcut="shortcut"
        @caret="emit('caret', $event)"
        @save="emit('save')"
      />
    </section>
    <section :aria-label="translate('Título e dados')">
      <h2>{{ translate('Título e dados') }}</h2>
      <HeadingFields
        with-mode
        :score="score"
        :disabled="disabled"
        @change="emit('heading', $event)"
        @more="emit('data')"
      />
      <label class="show"><input v-model="showTitle" type="checkbox" />{{ translate('Mostrar título na partitura') }}</label>
    </section>
  </aside>
</template>

<style scoped>
.text-panel {
  overflow: auto;
  width: clamp(300px, 28vw, 420px);
  padding: 4px 14px 14px;
}
section {
  flex: none;
  padding: 10px 0 14px;
}
section + section {
  border-top: 1px solid var(--rule-soft);
}
h2 {
  margin: 0 0 8px;
  font: 600 15px/20px var(--font-serif);
}
.show {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
}
</style>
