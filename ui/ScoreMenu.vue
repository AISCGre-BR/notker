<script setup lang="ts">
import NabcEditor from './NabcEditor.vue'
import AdvancedNote from './AdvancedNote.vue'
import type { Engraving } from './engraving'
import {
  attachments,
  patterns,
  shapeLabels,
  pitchedSigns,
  pitchedLabels,
  barLabels,
  extraBars,
} from './summary'
import { positions, staffIndex } from './model'
import { computed, ref, watchEffect, onMounted } from 'vue'
import {
  simpleShapes,
  pitchNames,
  type ContextTarget,
  type Score,
  type Action,
  type Operation,
  type Range,
} from './model'
const props = defineProps<{
  target: ContextTarget
  engraving: Engraving
  score: Score
  busy: boolean
  notice: string
}>()
const emit = defineEmits<{
  close: []
  change: [op: Operation]
  edit: [index: number, action: Action]
  lyric: [group: number]
  annotations: [group: number]
  span: [first: number, last: number]
  highlight: [range?: Range]
}>()
const box = ref<HTMLElement>()
const group = props.score.groups[props.target.group]
const notes = group.symbols.filter((s) => s.kind === 'note')
const index = props.target.index ?? notes[0]?.index
const note = notes.find((n) => n.index === index)
const first =
  notes.find((n) => n.glyph && n.index <= index && n.index + n.glyph.count > index) ?? note
const count = first?.glyph?.count ?? 1
const last = first && notes.find((n) => n.index === first.index + count - 1)
const scope = ref<keyof typeof labels>(
  props.target.nabc ? 'nabc' : props.target.index === undefined ? 'group' : 'note',
)
const segment = ref(
  props.target.nabc?.segment ??
    Math.max(
      0,
      group.segments?.findIndex((s) => s.first <= index && index < s.first + s.count) ?? 0,
    ),
)
const visitedNabc = ref(scope.value === 'nabc')
function setScope(id: keyof typeof labels) {
  if (id === 'nabc') visitedNabc.value = true
  scope.value = id
  section.value = 'main'
}
function trap(event: KeyboardEvent) {
  const items = Array.from(
    box.value?.querySelectorAll<HTMLElement>(
      'button:enabled,select:enabled,input:enabled,textarea:enabled,summary',
    ) ?? [],
  ).filter((el) => el.getClientRects().length)
  const at = items.indexOf(document.activeElement as HTMLElement)
  if (items.length) items[(at + (event.shiftKey ? -1 : 1) + items.length) % items.length].focus()
}
const next = props.score.groups[props.target.group + 1]
const labels = { note: 'Nota', figure: 'Neuma', group: 'Sílaba', nabc: 'NABC' } as const
const figures = {
  pes: 'Pes',
  clivis: 'Clivis',
  torculus: 'Torculus',
  porrectus: 'Porrectus',
  scandicus: 'Scandicus',
  climacus: 'Climacus',
}
const control = ref(',')
const after = ref(true)
const pattern = ref('fgh')
const heights = positions.slice(0, 2 * props.score.lines + 5)
const otherPitch = ref(heights[Math.max(0, staffIndex(note?.position ?? 'h') - 2)] || 'f')
const bracketKind = ref('ob')
const fixed = ref(true)
const lengthMM = ref(33)
const total = props.score.groups.reduce(
  (sum, g) => sum + g.symbols.filter((s) => s.kind === 'note').length,
  0,
)
const endNote = ref(Math.min(total, index + 3))
const stacked = note?.overlay || notes.some((n) => n.overlay && n.index + 1 === index)
function pressed(sign: string) {
  if (sign === '..') return note?.mora === 2
  if (sign === 'r') return note?.cavum && !note.linea
  if (sign === 'r0') return note?.linea
  return note?.special === Number(sign.slice(1))
}
function insertControl() {
  emit('change', {
    type: 'sign',
    group: props.target.group,
    anchor: index,
    after: after.value,
    sign: control.value,
  })
}
const choice = ref<keyof typeof figures>('pes')
const size = computed(() => (['pes', 'clivis'].includes(choice.value) ? 2 : 3))
const comment = ref(group.comments.join('\n'))
const split = ref(
  Math.max(
    1,
    notes.findIndex((n) => n.index === index),
  ),
)
const left = ref(group.lyric)
const right = ref('')
const section = ref<'main' | 'comments' | 'split'>('main')
const pos = ref({ left: props.target.x, top: props.target.y })
const marked = computed(() => {
  if (props.target.ordinal !== undefined || !note || !first || !last) return
  if (scope.value === 'nabc') {
    const s = group.segments?.[segment.value]
    return s?.count ? { first: s.first, last: s.first + s.count - 1 } : undefined
  }
  if (scope.value === 'figure') return { first: first.index, last: last.index }
  if (scope.value === 'group') return { first: notes[0].index, last: notes.at(-1)!.index }
  return { first: index, last: index }
})
watchEffect(() => emit('highlight', marked.value))
function mark(index: number, sign: string) {
  emit('change', { type: 'mark', index, sign })
}
function select() {
  if (marked.value) emit('span', marked.value.first, marked.value.last)
}
function insert(figure: boolean) {
  if (!first) return
  if (figure)
    emit('change', { type: 'replace', index: first.index, count, figure: { type: choice.value } })
  else emit('edit', index, choice.value)
}
const canJoin =
  next?.lyric &&
  group.lyric &&
  !group.nabc &&
  !next.nabc &&
  ![group, next].some((g) => g.symbols.some((s) => ['division', 'clef', 'break'].includes(s.kind)))
onMounted(() => {
  const el = box.value!
  const left = props.target.x + 324 < window.innerWidth ? props.target.x + 9 : props.target.x - 325
  pos.value = {
    left: Math.max(5, left),
    top: Math.max(5, Math.min(props.target.y - 18, window.innerHeight - 495)),
  }
  el.focus()
})
</script>
<template>
  <div class="back" @pointerdown.self="emit('close')" @contextmenu.prevent.self="emit('close')">
    <section
      ref="box"
      class="popup"
      role="dialog"
      aria-label="Editar na pauta"
      tabindex="-1"
      @keydown.stop
      @keydown.tab.prevent="trap"
      @keydown.esc.prevent="emit('close')"
      :style="{ left: pos.left + 'px', top: pos.top + 'px' }"
    >
      <div class="line">
        <strong
          >{{ group.lyric || 'Grupo ' + (target.group + 1)
          }}{{ note ? ' · ' + (pitchNames[note.pitch ?? ''] || note.position) : '' }}</strong
        ><button title="Fechar" @click="emit('close')">×</button>
      </div>
      <fieldset :disabled="busy">
        <template v-if="target.ordinal !== undefined">
          <button
            @click="
              emit('change', { type: 'removeSign', group: target.group, ordinal: target.ordinal })
            "
          >
            Remover sinal da pauta
          </button>
        </template>
        <template v-else>
          <div class="line">
            <button
              v-for="(label, id) in labels"
              :key="id"
              :aria-pressed="scope === id"
              :disabled="!note && id !== 'group' && id !== 'nabc'"
              @click="setScope(id)"
            >
              {{ label }}
            </button>
          </div>
          <small v-if="group.nabc && scope !== 'nabc'"
            >Confira o alinhamento NABC depois de editar.</small
          >
          <div v-if="visitedNabc" v-show="scope === 'nabc'">
            <NabcEditor
              v-model:segment="segment"
              :group="group"
              :score="score"
              :target="target"
              :engraving="engraving"
              @change="emit('change', $event)"
            />
          </div>
          <template v-if="scope === 'note' && note">
            <h4>Forma da nota {{ index + 1 }}</h4>
            <div class="grid">
              <button
                v-for="(label, shape) in simpleShapes"
                :key="shape"
                :aria-pressed="note.shape === label"
                @click="emit('edit', index, shape)"
              >
                {{ shapeLabels[shape] ?? label }}
              </button>
            </div>
            <h4>Sinais rítmicos</h4>
            <div class="grid">
              <button :aria-pressed="!!note.mora" @click="emit('edit', index, 'mora')">Mora</button>
              <button :aria-pressed="note.horizontal" @click="emit('edit', index, 'horizontal')">
                Episema H
              </button>
              <button :aria-pressed="note.vertical" @click="emit('edit', index, 'vertical')">
                Episema V
              </button>
            </div>
            <h4>Marcas da nota</h4>
            <div class="grid">
              <button
                v-for="[sign, label] in attachments"
                :key="sign"
                :aria-pressed="pressed(sign)"
                :title="label + ' · ' + sign"
                @click="mark(index, sign)"
              >
                {{ label }}
              </button>
            </div>
            <AdvancedNote :note="note" @change="emit('change', $event)" />
            <details>
              <summary>Polifonia e arcos</summary>
              <h4>Polifonia</h4>
              <button
                v-if="stacked"
                @click="emit('change', { type: 'overlay', index, pitch: null })"
              >
                Remover voz sobreposta
              </button>
              <template v-else>
                <div class="line">
                  <select v-model="otherPitch" aria-label="Altura da voz sobreposta">
                    <option v-for="p in heights.split('')" :key="p" :disabled="p === note.position">
                      {{ p }}
                    </option>
                  </select>
                  <button
                    :disabled="note.shape !== 'Punctum' || otherPitch === note.position"
                    @click="emit('change', { type: 'overlay', index, pitch: otherPitch })"
                  >
                    Sobrepor dois puncta cava
                  </button>
                </div>
                <small>Selecione um punctum e a altura da outra voz.</small>
              </template>
              <h4>Arco acima da pauta</h4>
              <button
                v-if="note.bracket && !note.bracket.endsWith('}]')"
                @click="emit('change', { type: 'bracket', index, kind: 'remove' })"
              >
                Remover arco
              </button>
              <template v-else>
                <select v-model="bracketKind" aria-label="Tipo de arco">
                  <option value="ob">Arco simples</option>
                  <option value="ocb">Chave</option>
                  <option value="ocba">Chave com acento</option>
                </select>
                <label><input type="checkbox" v-model="fixed" /> Comprimento fixo</label>
                <div class="line">
                  <label v-if="fixed"
                    ><input
                      type="number"
                      min="1"
                      max="210"
                      v-model.number="lengthMM"
                      aria-label="Comprimento do arco em milímetros"
                    />
                    mm</label
                  >
                  <label v-else
                    >Até a nota
                    <input
                      type="number"
                      :min="index + 2"
                      :max="total"
                      v-model.number="endNote"
                      aria-label="Nota final do arco"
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
                    Inserir arco
                  </button>
                </div>
              </template>
            </details>
            <template v-if="['Oriscus', 'OriscusScapus', 'Inclinatum'].includes(note.shape)">
              <h4>Orientação</h4>
              <div class="line">
                <button :aria-pressed="!note.orientation" @click="mark(index, 'auto')">
                  Automática
                </button>
                <button :aria-pressed="note.orientation === 'Ascending'" @click="mark(index, '1')">
                  Asc.
                </button>
                <button :aria-pressed="note.orientation === 'Descending'" @click="mark(index, '0')">
                  Desc.
                </button>
                <button
                  v-if="note.shape === 'Inclinatum'"
                  :aria-pressed="note.orientation === 'Upright'"
                  @click="mark(index, '2')"
                >
                  Reta
                </button>
              </div>
            </template>
            <h4>Após a nota {{ index + 1 }}</h4>
            <div v-if="note !== notes.at(-1)" class="grid pair">
              <button
                v-for="(label, sign) in {
                  '@': '@ Fundir',
                  '!': '! Sem espaço',
                  '/': '/ Separar',
                  '//': '// Espaço duplo',
                  '': 'Automático',
                }"
                :key="sign"
                @click="emit('change', { type: 'boundary', index, sign })"
              >
                {{ label }}
              </button>
            </div>
            <small v-else
              >Para editar a união, escolha a primeira de duas notas da mesma sílaba.</small
            >
            <div class="line">
              <button @click="emit('edit', index, 'insert')">Acrescentar uma nota</button
              ><button @click="emit('edit', index, 'remove')">Excluir</button>
            </div>
            <h4>Sinal de pauta</h4>
            <div class="line">
              <select v-model="after" aria-label="Posição do sinal">
                <option :value="false">Antes</option>
                <option :value="true">Depois</option>
              </select>
              <select v-model="control" aria-label="Sinal de pauta">
                <option value=",">Mínima</option>
                <option value=";">Menor</option>
                <option value=":">Maior</option>
                <option value="::">Final</option>
                <option v-for="(sign, key) in extraBars" :key="sign" :value="sign">
                  {{ barLabels[key] }} · {{ sign }}
                </option>
                <option
                  v-for="(sign, key) in pitchedSigns"
                  :key="sign"
                  :value="note.position + sign"
                >
                  {{ pitchedLabels[key] }} · {{ note.position + sign }}
                </option>
                <option value="z">Quebra justificada</option>
                <option value="z+">Justificada com custos</option>
                <option value="z-">Justificada sem custos</option>
                <option value="Z">Quebra irregular à direita</option>
                <option value="Z+">Irregular com custos</option>
                <option value="Z-">Irregular sem custos</option>
                <template v-for="line in score.lines" :key="line"
                  ><option :value="'c' + line">Dó · {{ line }}</option>
                  <option :value="'f' + line">Fá · {{ line }}</option>
                  <option :value="'cb' + line">Dó com bemol · {{ line }}</option></template
                >
              </select>
              <button @click="insertControl">Inserir</button>
            </div>
            <small v-if="control === 'z'">A quebra só pode ficar entre sílabas.</small>
            <small v-if="control.startsWith('c') || control.startsWith('f')"
              >As notas mantêm a posição na pauta e passam a soar na nova clave.</small
            >
          </template>
          <template v-else-if="scope === 'figure' && first && last">
            <h4>{{ first.glyph?.kind }} · {{ count }} nota(s)</h4>
            <small v-if="first.glyph?.onset === 'Fused'">{{
              first.onset === 'Fused' ? 'Fusão explícita (@)' : 'Fusão automática (@[…])'
            }}</small>
            <button @click="select">Selecionar neuma</button>
            <h4>Ataque · nota {{ first.index + 1 }}</h4>
            <button
              :aria-pressed="first.onset === 'InitioDebilis'"
              :disabled="first.onset === 'Fused'"
              @click="mark(first.index, '-')"
            >
              − Initio debilis
            </button>
            <small v-if="first.onset === 'Fused'">Retire a fusão antes de mudar o ataque.</small>
            <h4>Terminação · nota {{ last.index + 1 }}</h4>
            <div class="grid pair">
              <button :aria-pressed="!last.liquescence" @click="mark(last.index, 'normal')">
                Normal
              </button>
              <button
                :disabled="last.shape === 'OriscusScapus'"
                :aria-pressed="last.liquescence === 'Deminutus'"
                @click="mark(last.index, '~')"
              >
                ~ Deminutus
              </button>
              <button
                :disabled="last.shape.startsWith('Oriscus')"
                :aria-pressed="last.liquescence === 'AuctusAscending'"
                @click="mark(last.index, '&lt;')"
              >
                Auctus ↑
              </button>
              <button
                :disabled="last.shape.startsWith('Oriscus')"
                :aria-pressed="last.liquescence === 'AuctusDescending'"
                @click="mark(last.index, '&gt;')"
              >
                Auctus ↓
              </button>
            </div>
            <small v-if="last.shape.startsWith('Oriscus')"
              >Terminações incompatíveis com este oriscus estão desativadas.</small
            >
            <h4>Modelos do resumo GABC</h4>
            <select v-model="pattern" aria-label="Modelo de neuma">
              <option v-for="[code, name] in patterns" :key="code" :value="code">
                {{ code }} · {{ name }}
              </option>
            </select>
            <small
              >Substitui a nota {{ index + 1 }} pelo modelo transposto à sua altura. As demais notas
              permanecem.</small
            >
            <button @click="emit('change', { type: 'pattern', index, template: pattern })">
              Aplicar modelo
            </button>
            <h4>Figura</h4>
            <select aria-label="Figura" v-model="choice">
              <option v-for="(label, id) in figures" :value="id" :key="id">{{ label }}</option>
            </select>
            <small v-if="size < count"
              >Marcas das notas excedentes serão removidas. A terminação passa para a última
              nota.</small
            >
            <button @click="insert(true)">Substituir {{ count }} por {{ size }} notas</button>
            <button @click="insert(false)">
              Acrescentar {{ size - 1 }} a partir da nota {{ index + 1 }}
            </button>
          </template>
          <template v-else-if="section === 'comments'">
            <h4>Comentários desta sílaba</h4>
            <textarea aria-label="Comentários" v-model="comment" rows="5"></textarea>
            <small>Um por linha. Apague o texto para remover.</small>
            <button
              @click="
                emit('change', {
                  type: 'comment',
                  group: target.group,
                  comments: comment.split('\n'),
                })
              "
            >
              Aplicar comentários
            </button>
          </template>
          <template v-else-if="section === 'split'">
            <h4>Início da segunda sílaba</h4>
            <select v-model.number="split" aria-label="Dividir antes da nota">
              <option v-for="(n, i) in notes.slice(1)" :key="n.index" :value="i + 1">
                Nota {{ n.index + 1 }} · {{ pitchNames[n.pitch ?? ''] || n.position }}
              </option>
            </select>
            <input aria-label="Primeira sílaba" v-model="left" /><input
              aria-label="Segunda sílaba"
              v-model="right"
            />
            <small>{{ left }} ({{ split }}) – {{ right }} ({{ notes.length - split }})</small>
            <button
              :disabled="!left || !right"
              @click="
                emit('change', {
                  type: 'split',
                  group: target.group,
                  index: notes[split].index,
                  left,
                  right,
                })
              "
            >
              Dividir sílaba
            </button>
          </template>
          <template v-else-if="scope === 'group'">
            <h4>{{ notes.length }} nota(s) associadas</h4>
            <button v-if="note" @click="select">Selecionar sílaba</button>
            <button @click="emit('lyric', target.group)">Editar letra na pauta</button>
            <button @click="emit('annotations', target.group)">Tradução e texto auxiliar…</button>
            <button @click="section = 'comments'">Comentários ({{ group.comments.length }})</button>
            <button :disabled="group.nabc || notes.length < 2" @click="section = 'split'">
              Dividir sílaba…
            </button>
            <button
              :disabled="!canJoin"
              @click="emit('change', { type: 'join', group: target.group })"
            >
              Unir à próxima {{ canJoin ? ' · ' + group.lyric + next.lyric : '' }}
            </button>
            <small
              >Dividir exige duas notas. Unir exige sílabas vizinhas sem sinais de pauta. Sílabas
              com NABC não podem ser divididas nem unidas.</small
            >
          </template>
        </template>
      </fieldset>
      <p v-if="notice" role="alert">{{ notice }}</p>
    </section>
  </div>
</template>
<style scoped>
details {
  display: grid;
  gap: 6px;
}
summary {
  cursor: pointer;
  color: #a9c6e9;
  font-weight: 600;
  padding: 6px 0;
}
details select,
details label {
  margin: 4px 0;
}
details input[type='number'] {
  width: 56px;
}
.grid button {
  font-size: 12px;
  overflow-wrap: anywhere;
}
.back {
  position: fixed;
  inset: 0;
  z-index: 15;
}
.popup {
  position: fixed;
  box-sizing: border-box;
  width: 314px;
  max-height: min(490px, 96vh);
  overflow: auto;
  padding: 12px;
  background: #26292f;
  border: 1px solid #515863;
  border-radius: 10px;
  box-shadow: 0 9px 28px #0006;
  outline: none;
  font-size: 13px;
}
fieldset {
  margin: 0;
  padding: 0;
  min-width: 0;
  border: 0;
  display: grid;
  gap: 6px;
}
.line,
.grid {
  display: flex;
  gap: 5px;
  align-items: center;
}
.line strong {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.line button {
  flex: auto;
}
strong + button {
  max-width: 28px;
  font-size: 20px;
}
.grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
}
.pair {
  grid-template-columns: 1fr 1fr;
}
h4 {
  margin: 6px 0 1px;
  font-size: 12px;
  color: #a9c6e9;
}
button,
input,
select,
textarea {
  padding: 7px 6px;
  background: #373d46;
  color: #fff;
  border: 1px solid transparent;
  border-radius: 4px;
  font: inherit;
  min-width: 0;
}
button[aria-pressed='true'] {
  background: #264c76;
  border-color: #89baff;
}
small {
  font-size: 12px;
  color: #bfcde0;
  line-height: 1.4;
}
p {
  color: #ffd0b4;
}
</style>
