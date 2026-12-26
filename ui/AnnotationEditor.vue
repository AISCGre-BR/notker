<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { lyricAnnotations, replaceAnnotations } from './annotations'
const props = defineProps<{ lyric: string; busy: boolean; notice: string; start?: 'above' }>()
const dialog = ref<HTMLFormElement>()
const aboveField = ref<HTMLInputElement>()
onMounted(() => (props.start === 'above' ? (aboveField.value ?? dialog.value) : dialog.value)?.focus())
const emit = defineEmits<{ close: []; save: [lyric: string] }>()
const parts = lyricAnnotations(props.lyric)
const raw = ref(parts.lyric.replace(/<\/?nlba>/g, ''))
const above = ref(parts.above)
const translation = ref(parts.translation)
const end = ref(parts.translationEnd)
const noBreakStart = ref(parts.lyric.includes('<nlba>'))
const noBreakEnd = ref(parts.lyric.includes('</nlba>'))
const error = ref('')
const complex =
  (props.lyric.match(/<alt>/g)?.length ?? 0) > 1 ||
  (props.lyric.match(/\[(?!\/\])/g)?.length ?? 0) > 1 ||
  /<[^>]+>/.test(parts.above) ||
  /<[^>]+>/.test(parts.translation)
function save() {
  if (complex) return
  if (/[\[\]\r\n()%]/.test(translation.value) || /[<>\r\n()%]/.test(above.value)) {
    error.value = 'Use texto simples, sem delimitadores GABC, nas anotações.'
    return
  }
  emit(
    'save',
    replaceAnnotations(
      (noBreakStart.value ? '<nlba>' : '') + raw.value + (noBreakEnd.value ? '</nlba>' : ''),
      translation.value,
      above.value,
      end.value,
    ),
  )
}
</script>
<template>
  <div class="overlay sc-backdrop" @click.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form
      ref="dialog"
      tabindex="-1"
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Anotações GABC"
      @submit.prevent="save"
    >
      <h2 class="sc-dialog__title">Anotações da sílaba</h2>
      <div class="dialog-body" v-if="complex">
        <p>
          Esta sílaba contém anotações compostas. Edite-as diretamente em Código para preservar a
          ordem e a formatação.
        </p>
        <textarea class="sc-textarea" :value="lyric" readonly rows="3" />
      </div>
      <div class="dialog-body" v-else>
        <label class="sc-field"><span>Letra GABC</span><input v-model="raw" class="sc-input sc-serif" /></label>
        <label class="sc-field"
          ><span>Tradução abaixo da letra</span
          ><input v-model="translation" class="sc-input sc-serif" placeholder="Ex.: Senhor"
        /></label>
        <label class="sc-field"
          ><span>Texto acima da pauta <small>Em itálico, na cor das rubricas</small></span
          ><input ref="aboveField" v-model="above" class="sc-input sc-serif" placeholder="Ex.: Solo" /></label>
        <label class="check"
          ><input v-model="end" type="checkbox" /> Centralizar a tradução
          anterior até esta sílaba ([/])</label
        >
        <label class="check"
          ><input v-model="noBreakStart" type="checkbox" /> Iniciar área sem
          quebra de pauta</label
        >
        <label class="check"
          ><input v-model="noBreakEnd" type="checkbox" /> Encerrar área sem
          quebra de pauta</label
        >
        <small
          >As anotações serão gravadas no GABC. Para áreas sem quebra, marque o início e o fim em
          sílabas diferentes.</small
        >
      </div>
      <p v-if="error || notice" class="alert" role="alert">{{ error || notice }}</p>
      <div class="sc-dialog__actions">
        <button
          class="sc-btn sc-btn--elevated"
          type="button"
          @click="emit('close')"
        >
          Cancelar</button
        ><button
          class="sc-btn sc-btn--filled"
          type="submit"
          :disabled="busy || complex"
        >Aplicar</button>
      </div>
    </form>
  </div>
</template>
