<script setup lang="ts">
// A tradução inteira em um só campo, repartida pelas palavras cantadas.
import { computed, onMounted, ref } from 'vue'
import type { LyricChange } from './lyrics'
import type { Score } from './model'
import { assign, phrases, translationChanges, written } from './translation'
const props = defineProps<{ score: Score; busy: boolean; notice: string }>()
const emit = defineEmits<{ close: []; save: [changes: LyricChange[]] }>()
const list = computed(() => phrases(props.score.groups))
const initial = written(phrases(props.score.groups))
const text = ref(initial)
const lines = computed(() => assign(text.value, list.value))
const invalid = computed(() => /[()[\]<>%$]/.exec(text.value)?.[0])
const field = ref<HTMLTextAreaElement>()
onMounted(() => field.value?.focus())
function save() {
  if (invalid.value || text.value === initial) return
  emit('save', translationChanges(text.value, props.score.groups))
}
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="translation-title"
      @submit.prevent="save"
    >
      <h2 id="translation-title" class="sc-dialog__title">Tradução da peça</h2>
      <div class="dialog-body">
        <label class="sc-field">
          <span>Texto inteiro <small>Uma linha para cada frase cantada, ou tudo seguido.</small></span>
          <textarea
            ref="field"
            v-model="text"
            class="sc-textarea sc-serif"
            rows="7"
            placeholder="Cole ou escreva a tradução"
            :disabled="busy"
          />
        </label>
        <p class="hint">
          As frases terminam nas barras menor, maior e final. As palavras se repartem sob a letra. Para
          acertar uma sílaba, use Anotações da sílaba.
        </p>
        <ol class="phrases" aria-label="Como a tradução fica">
          <li v-for="(phrase, i) in list" :key="i">
            <span class="sc-serif">{{ phrase.lyric || '∅' }}</span>
            <em class="sc-serif">{{ lines[i] || '—' }}</em>
          </li>
        </ol>
      </div>
      <p v-if="invalid" class="alert" role="alert">
        Retire o sinal {{ invalid }} do texto. O GABC o usa com outro sentido.
      </p>
      <p v-else-if="notice" class="alert" role="alert">{{ notice }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn" type="button" :disabled="busy || !text" @click="text = ''">Limpar</button>
        <button class="sc-btn sc-btn--elevated" type="button" @click="emit('close')">Cancelar</button>
        <button
          class="sc-btn sc-btn--filled"
          type="submit"
          :disabled="busy || !!invalid || text === initial"
        >
          Aplicar
        </button>
      </div>
    </form>
  </div>
</template>

<style scoped>
.sc-textarea {
  width: 100%;
  font-size: 15px;
}
.phrases {
  margin: 0;
  padding: 0;
  border-top: 1px solid var(--rule-soft);
  list-style: none;
}
.phrases li {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  padding: 6px 0;
  border-bottom: 1px solid var(--rule-soft);
  font-size: 14px;
  line-height: 19px;
}
.phrases em {
  color: var(--ink-soft);
}
.sc-dialog__actions > :first-child {
  margin-right: auto;
}
</style>
