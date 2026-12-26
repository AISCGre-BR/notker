<script setup lang="ts">
// O texto acima da pauta não faz parte da letra: tem janela, fonte, tamanho e cor próprios.
import { computed, onMounted, ref } from 'vue'
import { annotationText, lyricAnnotations } from './annotations'
import { plainText, type Group } from './model'
import { aboveOfNote, complexAbove } from './above'
const props = defineProps<{ target: Group; note?: number; busy: boolean; notice: string }>()
const emit = defineEmits<{ close: []; save: [text: string]; style: [] }>()
const source =
  props.note === undefined
    ? lyricAnnotations(props.target.lyric).above
    : aboveOfNote(props.target, props.note)
const complex = props.note === undefined && complexAbove(props.target.lyric)
const initial = annotationText(source)
const text = ref(initial)
const invalid = computed(() => /[()[\]<>%$|]/.exec(text.value)?.[0])
const field = ref<HTMLInputElement>()
onMounted(() => field.value?.select())
function save() {
  if (!invalid.value && !complex) emit('save', text.value.trim())
}
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form
      class="sc-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="above-title"
      @submit.prevent="save"
    >
      <h2 id="above-title" class="sc-dialog__title">Texto acima da pauta</h2>
      <p v-if="complex" class="hint">
        Este texto tem formatação ou mais de uma parte. Edite-o em Código para não perdê-las.
      </p>
      <label v-else class="sc-field">
        <span
          >{{ note === undefined ? 'Sobre a sílaba' : 'Sobre a nota' }}
          {{ plainText(target.lyric) && '“' + plainText(target.lyric) + '”' }}</span
        >
        <input
          ref="field"
          v-model="text"
          class="sc-input sc-serif"
          placeholder="Ex.: Solo"
          :disabled="busy"
        />
      </label>
      <p v-if="invalid" class="alert" role="alert">
        Retire o sinal {{ invalid }}. O GABC o usa com outro sentido.
      </p>
      <p v-else-if="notice" class="alert" role="alert">{{ notice }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn" type="button" @click="emit('style')">Fonte, tamanho e cor…</button>
        <button
          v-if="initial && !complex"
          class="sc-btn sc-btn--danger"
          type="button"
          :disabled="busy"
          @click="emit('save', '')"
        >
          Apagar
        </button>
        <button class="sc-btn sc-btn--elevated" type="button" @click="emit('close')">Cancelar</button>
        <button
          class="sc-btn sc-btn--filled"
          type="submit"
          :disabled="busy || complex || !!invalid || text.trim() === initial"
        >
          Aplicar
        </button>
      </div>
    </form>
  </div>
</template>

<style scoped>
.sc-dialog {
  width: min(460px, 100%);
}
.sc-dialog__actions > :first-child {
  margin-right: auto;
}
</style>
