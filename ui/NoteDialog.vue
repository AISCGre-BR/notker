<script lang="ts">
// A janela é refeita a cada mudança; a seção aberta continua.
let lastOpen = 'patterns'
let lastRequest = 0
</script>
<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
// Os ajustes raros de uma nota. Os do dia a dia ficam na paleta e no botão direito.
import AdvancedNote from './AdvancedNote.vue'
import NoteSpacing from './NoteSpacing.vue'
import { patterns } from './summary'
import {
  pitchNames,
  plainText,
  positions,
  staffIndex,
  type Action,
  type Note,
  type Operation,
  type Score,
} from './model'
import { computed, nextTick, onMounted, ref } from 'vue'
const props = defineProps<{
  figureRequest?: number
  score: Score
  group: number
  note: Note
  busy: boolean
  notice: string
}>()
const emit = defineEmits<{
  close: []
  change: [op: Operation]
  edit: [index: number, action: Action]
}>()
const box = ref<HTMLElement>()
onMounted(() => box.value?.focus())
const { note } = props
const group = props.score.groups[props.group]
const notes = group.symbols.filter((s) => s.kind === 'note')
const index = note.index
const first =
  notes.find((n) => n.glyph && n.index <= index && n.index + n.glyph.count > index) ?? note
const count = first.glyph?.count ?? 1
const following = notes[notes.findIndex((n) => n.index === index) + 1]
if (props.figureRequest && props.figureRequest !== lastRequest) {
  lastRequest = props.figureRequest
  lastOpen = 'patterns'
}
const open = ref(lastOpen)
async function toggle(id: string) {
  open.value = lastOpen = open.value === id ? '' : id
  await nextTick()
  box.value?.querySelector('details[open]')?.scrollIntoView({ block: 'nearest' })
}
const figures = {
  pes: 'Pes',
  clivis: 'Clivis',
  torculus: 'Torculus',
  porrectus: 'Porrectus',
  scandicus: 'Scandicus',
  climacus: 'Climacus',
}
const heights = positions.slice(0, 2 * props.score.lines + 5)
const otherPitch = ref(heights[Math.max(0, staffIndex(note.position) - 2)] || 'f')
const bracketKind = ref('ob')
const fixed = ref(true)
const lengthMM = ref(33)
const total = props.score.groups.reduce(
  (sum, g) => sum + g.symbols.filter((s) => s.kind === 'note').length,
  0,
)
const endNote = ref(Math.min(total, index + 3))
const stacked = note.overlay || notes.some((n) => n.overlay && n.index + 1 === index)
/** Um neuma simples ou o código de um modelo. */
const choice = ref('pes')
const figure = computed(() =>
  choice.value in figures ? (choice.value as keyof typeof figures) : undefined,
)
const size = computed(() => (['pes', 'clivis'].includes(choice.value) ? 2 : 3))
function mark(sign: string) {
  emit('change', { type: 'mark', index, sign })
}
function replaceFigure() {
  if (figure.value)
    emit('change', { type: 'replace', index: first.index, count, figure: { type: figure.value } })
}
</script>
<template>
  <div class="overlay sc-backdrop" @pointerdown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <section v-dialog
      ref="box"
      tabindex="-1"
      class="sc-dialog wide-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="note-title"
    >
      <h2 id="note-title" class="sc-dialog__title">
        {{ translate('Ajustes avançados ·') }}
        {{ [plainText(group.lyric), pitchNames[note.pitch ?? ''] || note.position].filter(Boolean).join(' · ') }}
      </h2>
      <fieldset class="dialog-body dense" :disabled="busy">
        <small v-if="group.nabc">{{ translate('Confira o alinhamento NABC depois de editar.') }}</small>
        <template v-if="['Oriscus', 'OriscusScapus', 'Inclinatum'].includes(note.shape)">
          <h4>{{ translate('Orientação') }}</h4>
          <div class="line">
            <button :aria-pressed="!note.orientation" @click="mark('auto')">
              {{ translate('Automática') }}
            </button>
            <button
              :aria-pressed="note.orientation === 'Ascending'"
              @click="mark('1')"
            >
              {{ translate('Asc.') }}
            </button>
            <button
              :aria-pressed="note.orientation === 'Descending'"
              @click="mark('0')"
            >
              {{ translate('Desc.') }}
            </button>
            <button
              v-if="note.shape === 'Inclinatum'"
              :aria-pressed="note.orientation === 'Upright'"
              @click="mark('2')"
            >
              {{ translate('Reta') }}
            </button>
          </div>
        </template>
        <details :open="open === 'patterns'">
          <summary @click.prevent="toggle('patterns')">{{ translate('Trocar ou acrescentar notas') }}</summary>
          <select v-model="choice" :aria-label="translate('Modelo de neuma')">
            <optgroup :label="translate('Neumas')">
              <option v-for="(label, id) in figures" :key="id" :value="id">{{ label }}</option>
            </optgroup>
            <optgroup :label="translate('Modelos em GABC')">
              <option v-for="[code, name] in patterns" :key="code" :value="code">
                {{ name }} · {{ code }}
              </option>
            </optgroup>
          </select>
          <template v-if="figure">
            <small v-if="size < count"
              >{{ translate('Marcas das notas excedentes serão removidas. A terminação passa para a última nota.') }}</small
            >
            <button @click="replaceFigure">{{ translate('Substituir') }} {{ count }} {{ translate('por') }} {{ size }} {{ translate('notas') }}</button>
            <button @click="emit('edit', index, figure)">
              {{ translate('Acrescentar') }} {{ size - 1 }} {{ translate('a partir da nota') }} {{ index + 1 }}
            </button>
          </template>
          <template v-else>
            <small
              >{{ translate('Substitui a nota') }} {{ index + 1 }} {{ translate('pelo modelo, transposto à altura dela. As demais notas permanecem.') }}</small
            >
            <button @click="emit('change', { type: 'pattern', index, template: choice })">
              {{ translate('Aplicar modelo') }}
            </button>
          </template>
        </details>
        <NoteSpacing
          :note="note"
          :next="following"
          :open="open === 'space'"
          @toggle="toggle('space')"
          @change="emit('change', $event)"
        />
        <details :open="open === 'poly'">
          <summary @click.prevent="toggle('poly')">
            {{ translate('Polifonia e arcos') }}<small v-if="stacked || note.bracket">{{ translate('em uso') }}</small>
          </summary>
          <h4>{{ translate('Polifonia') }}</h4>
          <button v-if="stacked" @click="emit('change', { type: 'overlay', index, pitch: null })">
            {{ translate('Remover voz sobreposta') }}
          </button>
          <template v-else>
            <div class="line">
              <select v-model="otherPitch" :aria-label="translate('Altura da voz sobreposta')">
                <option v-for="p in heights.split('')" :key="p" :disabled="p === note.position">
                  {{ p }}
                </option>
              </select>
              <button
                :disabled="note.shape !== 'Punctum' || otherPitch === note.position"
                @click="emit('change', { type: 'overlay', index, pitch: otherPitch })"
              >
                {{ translate('Sobrepor dois puncta cava') }}
              </button>
            </div>
            <small>{{ translate('Selecione um punctum e a altura da outra voz.') }}</small>
          </template>
          <h4>{{ translate('Arco acima da pauta') }}</h4>
          <button
            v-if="note.bracket && !note.bracket.endsWith('}]')"
            @click="emit('change', { type: 'bracket', index, kind: 'remove' })"
          >
            {{ translate('Remover arco') }}
          </button>
          <template v-else>
            <select v-model="bracketKind" :aria-label="translate('Tipo de arco')">
              <option value="ob">{{ translate('Arco simples') }}</option>
              <option value="ocb">{{ translate('Chave') }}</option>
              <option value="ocba">{{ translate('Chave com acento') }}</option>
            </select>
            <label><input type="checkbox" v-model="fixed" /> {{ translate('Comprimento fixo') }}</label>
            <div class="line">
              <label v-if="fixed"
                ><input
                  type="number"
                  min="1"
                  max="210"
                  v-model.number="lengthMM"
                  :aria-label="translate('Comprimento do arco em milímetros')"
                />
                mm</label
              >
              <label v-else
                >{{ translate('Até a nota') }}
                <input
                  type="number"
                  :min="index + 2"
                  :max="total"
                  v-model.number="endNote"
                  :aria-label="translate('Nota final do arco')"
              /></label>
              <button
                :disabled="
                  fixed
                    ? !Number.isInteger(lengthMM) || lengthMM < 1 || lengthMM > 210
                    : !Number.isInteger(endNote) || endNote <= index + 1 || endNote > total
                "
                @click="
                  emit('change', {
                    type: 'bracket',
                    index,
                    kind: bracketKind,
                    ...(fixed ? { mm: lengthMM } : { end: endNote - 1 }),
                  })
                "
              >
                {{ translate('Inserir arco') }}
              </button>
            </div>
          </template>
        </details>
        <AdvancedNote
          :note="note"
          :group="props.group"
          :open="open === 'advanced'"
          @toggle="toggle('advanced')"
          @change="emit('change', $event)"
        />
      </fieldset>
      <p v-if="notice" class="alert" role="alert">{{ notice }}</p>
      <div class="sc-dialog__actions">
        <button class="sc-btn sc-btn--filled" type="button" @click="emit('close')">{{ translate('Concluir') }}</button>
      </div>
    </section>
  </div>
</template>
<style scoped>
.sc-dialog {
  outline: none;
}
fieldset {
  min-width: 0;
  margin: 0;
  padding: 0;
  border: 0;
}
details {
  border-top: 1px solid var(--rule-soft);
}
summary {
  margin: 0;
}
summary small {
  margin-left: 8px;
  font-weight: 400;
}
details > button {
  width: 100%;
  margin: 3px 0;
}
details select,
details label {
  margin: 4px 0;
}
details input[type='number'] {
  width: 56px;
}
.line {
  display: flex;
  gap: 6px;
  align-items: center;
}
.line button {
  flex: auto;
}
</style>
