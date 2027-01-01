<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { ref, onMounted } from 'vue'
import { lyricAnnotations, replaceAnnotations } from './annotations'
import { readInk, stripInk, withInk } from './ink'
const props = defineProps<{ lyric: string; busy: boolean; notice: string }>()
const dialog = ref<HTMLFormElement>()
onMounted(() => dialog.value?.focus())
const emit = defineEmits<{ close: []; save: [lyric: string]; translate: [] }>()
const parts = lyricAnnotations(props.lyric)
const lyricText = parts.lyric.replace(/<\/?nlba>/g, '')
const raw = ref(stripInk(lyricText))
const translation = ref(stripInk(parts.translation))
const end = ref(parts.translationEnd)
const noBreakStart = ref(parts.lyric.includes('<nlba>'))
const noBreakEnd = ref(parts.lyric.includes('</nlba>'))
const error = ref('')
const edited = () =>
  JSON.stringify([raw.value, translation.value, end.value, noBreakStart.value, noBreakEnd.value])
const opening = edited()
/** Um clique fora só fecha a janela se nada foi mudado nela. */
function leave() {
  if (edited() === opening) emit('close')
  else error.value = translate('Há mudanças não aplicadas. Use Aplicar ou Cancelar.')
}
const complex =
  (props.lyric.match(/<alt>/g)?.length ?? 0) > 1 ||
  (props.lyric.match(/\[(?!\/\])/g)?.length ?? 0) > 1 ||
  /<[^>]+>/.test(stripInk(parts.above)) ||
  /<[^>]+>/.test(stripInk(parts.translation))
function save() {
  if (complex) return
  if (/[\[\]\r\n()%]/.test(translation.value)) {
    error.value = translate('Use texto simples, sem delimitadores GABC, nas anotações.')
    return
  }
  emit(
    'save',
    replaceAnnotations(
      withInk(
        (noBreakStart.value ? '<nlba>' : '') + raw.value + (noBreakEnd.value ? '</nlba>' : ''),
        readInk(lyricText),
        true,
      ),
      withInk(translation.value, readInk(parts.translation), true),
      parts.above,
      end.value,
    ),
  )
}
</script>
<template>
  <div class="overlay sc-backdrop" @pointerdown.self="leave" @keydown.esc.stop="emit('close')">
    <form v-dialog
      ref="dialog"
      tabindex="-1"
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      :aria-label="translate('Anotações GABC')"
      @submit.prevent="save"
    >
      <h2 class="sc-dialog__title">{{ translate('Anotações da sílaba') }}</h2>
      <div class="dialog-body" v-if="complex">
        <p>
          {{ translate('Esta sílaba contém anotações compostas. Edite-as diretamente em Código para preservar a ordem e a formatação.') }}
        </p>
        <textarea class="sc-textarea" :value="lyric" readonly rows="3" />
      </div>
      <div class="dialog-body" v-else>
        <label class="sc-field"><span>{{ translate('Letra GABC') }}</span><input v-model="raw" class="sc-input sc-serif" /></label>
        <label class="sc-field"
          ><span>{{ translate('Tradução abaixo da letra') }}</span
          ><input v-model="translation" class="sc-input sc-serif" :placeholder="translate('Ex.: Senhor')"
        /></label>
        <button class="sc-btn whole" type="button" @click="emit('translate')">
          {{ translate('Traduzir a peça inteira…') }}
        </button>
        <label class="check"
          ><input v-model="end" type="checkbox" /> {{ translate('Centralizar a tradução anterior até esta sílaba ([/])') }}</label
        >
        <label class="check"
          ><input v-model="noBreakStart" type="checkbox" /> {{ translate('Iniciar área sem quebra de pauta') }}</label
        >
        <label class="check"
          ><input v-model="noBreakEnd" type="checkbox" /> {{ translate('Encerrar área sem quebra de pauta') }}</label
        >
        <small
          >{{ translate('As anotações serão gravadas no GABC. Para áreas sem quebra, marque o início e o fim em sílabas diferentes.') }}</small
        >
      </div>
      <p v-if="error || notice" class="alert" role="alert">{{ error || notice }}</p>
      <div class="sc-dialog__actions">
        <button
          class="sc-btn sc-btn--elevated"
          type="button"
          @click="emit('close')"
        >
          {{ translate('Cancelar') }}</button
        ><button
          class="sc-btn sc-btn--filled"
          type="submit"
          :disabled="busy || complex"
        >{{ translate('Aplicar') }}</button>
      </div>
    </form>
  </div>
</template>
<style scoped>
.whole {
  justify-self: start;
}
</style>
