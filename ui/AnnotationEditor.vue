<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { lyricAnnotations, replaceAnnotations } from './annotations'
const props = defineProps<{ lyric: string; busy: boolean; notice: string }>()
const dialog = ref<HTMLFormElement>()
onMounted(() => dialog.value?.focus())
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
  <div class="advanced-back" @click.self="emit('close')" @keydown.esc.stop="emit('close')">
    <form
      ref="dialog"
      tabindex="-1"
      class="advanced-dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Anotações GABC"
      @submit.prevent="save"
    >
      <header>
        <strong>Anotações da sílaba</strong
        ><button type="button" aria-label="Fechar" @click="emit('close')">×</button>
      </header>
      <div class="advanced-body" v-if="complex">
        <p>
          Esta sílaba contém anotações compostas. Edite-as diretamente em Código para preservar a
          ordem e a formatação.
        </p>
        <textarea :value="lyric" readonly rows="3" />
      </div>
      <div class="advanced-body" v-else>
        <label>Letra GABC <input v-model="raw" /></label>
        <label
          >Tradução abaixo da letra <input v-model="translation" placeholder="Ex.: Senhor"
        /></label>
        <label>Texto acima da pauta <input v-model="above" placeholder="Ex.: Solo" /></label>
        <label class="advanced-row"
          ><input v-model="end" type="checkbox" style="width: auto" /> Centralizar a tradução
          anterior até esta sílaba ([/])</label
        >
        <label class="advanced-row"
          ><input v-model="noBreakStart" type="checkbox" style="width: auto" /> Iniciar área sem
          quebra de pauta</label
        >
        <label class="advanced-row"
          ><input v-model="noBreakEnd" type="checkbox" style="width: auto" /> Encerrar área sem
          quebra de pauta</label
        >
        <small
          >As anotações serão gravadas no GABC. Para áreas sem quebra, marque o início e o fim em
          sílabas diferentes.</small
        >
      </div>
      <p v-if="error || notice" role="alert">{{ error || notice }}</p>
      <footer>
        <button type="button" @click="emit('close')">Cancelar</button
        ><button type="submit" :disabled="busy || complex">Aplicar</button>
      </footer>
    </form>
  </div>
</template>
