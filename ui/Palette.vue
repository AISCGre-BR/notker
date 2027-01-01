<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, ref, watch } from 'vue'
import { ChevronRight, Search, X } from '@lucide/vue'
import Clef from './Clef.vue'
import Glyph from './Glyph.vue'
import { fold } from './actions'
import { sectionIcons } from './paletteSections'
import {
  attachments,
  barLabels,
  liquescences,
  pitchedLabels,
  pitchedSigns,
  shapeLabels,
} from './summary'
import { accidentals, custos, fontSize } from './greciliae'
import { signs, simpleShapes, type Action, type Liquescence, type Note, type MusicSymbol, clefSign, positions, tools, type Tool as InsertionTool } from './model'

const props = defineProps<{
  beginner?: boolean
  note?: Note
  /** Todas as notas selecionadas. Os sinais valem para elas em conjunto. */
  notes: Note[]
  /** A primeira e a última nota do neuma atual, que recebem a liquescência. */
  neume?: { first: Note; last: Note }
  /** Há notas escolhidas: um clique numa forma muda a delas, em vez de inserir. */
  changing: boolean
  division?: string
  control?: MusicSymbol
  staffLines: number
  canEditControl?: boolean
  contextSection?: string
  tool?: InsertionTool
  canInsert: boolean
}>()
/** Seções abertas. As outras mostram só o título. */
const open = defineModel<string[]>('open', { required: true })
const emit = defineEmits<{
  replaceDivision: [sign: string]
  replaceSign: [sign: string]
  insertNotes: []
  edit: [action: Action]
  drag: [action: Action]
  dropEnd: []
  tool: [shape?: InsertionTool]
  /** Põe a divisão logo depois da nota atual. */
  after: [division: InsertionTool]
  /** Liga ou desliga um sinal do GABC na nota ou no neuma. */
  mark: [sign: string]
}>()
function begin(event: DragEvent, action: Action) {
  if (!event.dataTransfer) return
  event.dataTransfer.setData('application/x-notker', action)
  event.dataTransfer.effectAllowed = 'copy'
  emit('drag', action)
}
function simple(action: Action): action is InsertionTool {
  return action in tools
}
const isDivision = (action: Action) =>
  action in barLabels || ['minima', 'minor', 'maior', 'finalis'].includes(action)
const isShape = (action: Action): action is keyof typeof simpleShapes => action in simpleShapes
const changes = (action: Action) => props.changing && !!props.note && isShape(action)
function barSign(action: Action) {
  if (props.division && isDivision(action)) return signs[action as keyof typeof signs]
}
/** Clicar na paleta contextual edita o sinal, não ativa uma nova inserção. */
function controlSign(action: Action) {
  const control = props.control
  if (control?.kind === 'clef' && ['c', 'cb', 'f', 'fb'].includes(action))
    return action + control.line
  if (control?.kind === 'break' && (action === 'break' || action === 'ragged'))
    return signs[action] + (control.custos === null ? '' : control.custos ? '+' : '-')
  if (control?.kind === 'accidental' && ['flat', 'natural', 'sharp'].includes(action))
    return control.position + pitchedSigns[action as keyof typeof pitchedSigns]
  return undefined
}
function ownControlSign() {
  const control = props.control
  if (control?.kind === 'clef') return clefSign(control)
  if (control?.kind === 'break') return (control.ragged ? 'Z' : 'z') +
    (control.custos === null ? '' : control.custos ? '+' : '-')
  if (control?.kind === 'accidental') return control.position + control.sign
}
/** A divisão atual ou a forma comum a todas as notas escolhidas. */
function current(action: Action) {
  const sign = barSign(action)
  if (sign) return sign === props.division
  const replacement = controlSign(action)
  if (replacement) return replacement === ownControlSign()
  return changes(action) &&
    isShape(action) &&
    props.notes.every((note) => note.shape === simpleShapes[action])
}
const chosenLabel = computed(() =>
  props.notes.length > 1 ? 'as notas selecionadas' : 'a nota selecionada',
)
/** O que o clique faz, e o que ele faz com `Shift`. */
function insertTitle(action: Action, label: string) {
  if (barSign(action)) return translate('Trocar divisão') + ' · ' + translate(label)
  if (controlSign(action)) return translate('Trocar sinal') + ' · ' + translate(label)
  if (changes(action)) return `Mudar ${chosenLabel.value} para ${label} · Shift + clique para inserir`
  const insert = 'Inserir ' + label
  if (!props.note) return insert
  if (isDivision(action)) return insert + ' · Shift + clique para pôr depois da nota atual'
  return isShape(action) ? insert + ' · Shift + clique para mudar ' + chosenLabel.value : insert
}
function choose(action: Action, shift: boolean) {
  const sign = barSign(action)
  if (sign) {
    if (props.division !== sign) emit('replaceDivision', sign)
    return
  }
  const replacement = controlSign(action)
  if (replacement && !shift) {
    if (replacement !== ownControlSign()) emit('replaceSign', replacement)
    return
  }
  if (!simple(action)) return emit('edit', action)
  if (shift && props.note && isDivision(action)) return emit('after', action)
  if (props.note && isShape(action) && changes(action) !== shift) {
    if (!current(action)) emit('edit', action)
    return
  }
  emit('tool', props.tool === action ? undefined : action)
}
const marks: Partial<Record<Action, (note: Note) => boolean>> = {
  mora: (note) => !!note.mora,
  horizontal: (note) => note.horizontal,
  vertical: (note) => note.vertical,
}
/** 'mixed' quando só parte da seleção tem o sinal. */
function held(action: Action) {
  const has = marks[action]
  if (!has) return
  const count = props.notes.filter(has).length
  return count && count < props.notes.length ? 'mixed' : !!count
}
function markTitle(action: Action, label: string) {
  if (!props.note) return 'Selecione uma nota'
  if (props.notes.length < 2 || !marks[action]) return label
  return label + (held(action) ? ' · tirar das ' : ' · pôr nas ') + props.notes.length + ' notas'
}
type Tool = [Action, string, string?]
type Sign = readonly [sign: string, label: string]
const tails: Record<string, Liquescence> = {
  '~': 'Deminutus',
  '<': 'AuctusAscending',
  '>': 'AuctusDescending',
}
/** O que cada sinal acrescenta ao desenho do punctum. */
const strokes: Record<string, string> = {
  '-': 'M-12 1h3v3h-3z',
  '..': 'M8-2h1M8 4h1',
  r0: 'M-8-9V9M8-9V9',
  r1: 'M-3-8L3-13',
  r2: 'M3-8L-3-13',
  r3: 'M-3-11a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
  r4: 'M-4-12a4 4 0 0 0 8 0',
  r5: 'M-4-8a4 4 0 0 1 8 0',
}
function signed(sign: string) {
  if (sign === '-') return props.neume?.first.onset === 'InitioDebilis'
  if (tails[sign]) return props.neume?.last.liquescence === tails[sign]
  return props.notes.some((n) => {
    if (sign === '..') return n.mora === 2
    if (sign === 'r') return n.cavum && !n.linea
    if (sign === 'r0') return n.linea
    return n.special === Number(sign.slice(1))
  })
}
function unavailable(sign: string) {
  if (!props.note || !props.neume) return true
  const { first, last } = props.neume
  if (sign === '-') return first.onset === 'Fused'
  if (sign === '~') return last.shape === 'OriscusScapus'
  return !!tails[sign] && last.shape.startsWith('Oriscus')
}
function signTitle(sign: string, label: string) {
  if (!props.note) return 'Selecione uma nota'
  if (unavailable(sign))
    return sign === '-' ? 'Retire a fusão antes de mudar o ataque' : 'Não vale para este oriscus'
  if (sign === '-') return label + ' · vale para a primeira nota do neuma'
  if (tails[sign]) return label + ' · vale para a última nota do neuma'
  return label + ' · ' + sign
}
const sections: { name: string; tools: Tool[]; signs?: readonly Sign[]; words?: string }[] = [
  {
    name: 'Neumas simples',
    tools: (Object.keys(simpleShapes) as (keyof typeof simpleShapes)[]).map((shape) => [
      shape,
      shapeLabels[shape] ?? simpleShapes[shape],
    ]),
  },
  {
    name: 'Sinais rítmicos',
    tools: [
      ['mora', 'Mora', 'M-10-4H0V5H-10Z M5 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0'],
      ['horizontal', 'Episema H', 'M-5-3H5V6H-5Z M-7-9H7'],
      ['vertical', 'Episema V', 'M-5-6H5V3H-5Z M0 6V12'],
    ],
  },
  {
    name: 'Liquescência',
    tools: [],
    signs: liquescences,
    words: 'liquescente cephalicus epiphonus ancus ataque terminação',
  },
  {
    name: 'Divisões',
    tools: [
      ['minima', 'Mínima', 'M0-13V-4'],
      ['minor', 'Menor', 'M0-6V6'],
      ['maior', 'Maior', 'M0-10V11'],
      ['finalis', 'Final', 'M-3-10V11 M3-10V11'],
    ],
  },
  {
    name: 'Divisões complementares',
    tools: (Object.keys(barLabels) as (keyof typeof barLabels)[]).map((key) => [
      key,
      barLabels[key],
      {
        virgula: 'M-2-9Q6-4-2 2Q0-4-2-9',
        bar1: 'M0 1V12',
        bar2: 'M0 4V15',
        bar3: 'M0-6V5',
        bar6: 'M0-12V1',
      }[key],
    ]),
  },
  {
    name: 'Acidentes e custos',
    tools: (Object.keys(pitchedLabels) as (keyof typeof pitchedLabels)[]).map((key) => [
      key,
      pitchedLabels[key],
    ]),
  },
  {
    name: 'Claves e quebras',
    tools: [
      ['c', 'Clave de dó'],
      ['f', 'Clave de fá'],
      ['cb', 'Dó com ♭'],
      ['fb', 'Fá com ♭'],
      // As notas ocupam a linha toda ou ficam juntas, com o resto da pauta vazio.
      [
        'break',
        'Quebra esticada',
        'M-16-2H16M-15-9h4v4h-4zM-2-9h4v4h-4zM11-9h4v4h-4zM10 4V9M10 9H-6M-6 9L-2 5M-6 9L-2 13',
      ],
      [
        'ragged',
        'Quebra sem esticar',
        'M-16-2H16M-15-9h4v4h-4zM-8-9h4v4h-4zM-1-9h4v4h-4zM10 4V9M10 9H-6M-6 9L-2 5M-6 9L-2 13',
      ],
    ],
  },
  { name: 'Marcas da nota', tools: [], signs: attachments, words: 'nota vazada' },
]
const query = ref('')

const showAll = ref(false)
watch(() => !!props.division, (division) => {
  showAll.value = false
  if (!division) return
  const bars = sections.filter(section => section.name.startsWith('Divisões'))
  open.value = [...new Set([...open.value, ...bars.map(section => section.name)])]
})
watch(() => [props.contextSection, props.control?.kind], () => { showAll.value = false })
const contextual = computed(() => !query.value && (!!props.division || props.changing || !!props.contextSection))
const filtered = computed(() => {
  const term = fold(query.value).trim()
  const match = (s: string) => fold(s).includes(term) || fold(translate(s)).includes(term)
  return sections
    .filter(({ name }) => {
      if (!contextual.value || showAll.value) return true
      if (props.division || props.contextSection === 'Divisões') return name.startsWith('Divisões')
      if (props.contextSection && props.contextSection !== 'Neumas simples') return name === props.contextSection
      // Shift + clique insere uma divisão depois da nota escolhida.
      return name !== 'Claves e quebras' && name !== 'Acidentes e custos'
    })
    .map((section) => ({
      ...section,
      tools: section.tools.filter(([action, label]) => {
        if (contextual.value && !showAll.value && props.control && props.control.kind !== 'division') {
          if (!controlSign(action)) return false
        }
        return match(label) || match(section.name)
      }),
      signs: section.signs?.filter(
        ([, label]) => match(label) || match(section.name + ' ' + (section.words ?? '')),
      ),
    }))
    .filter((section) => section.tools.length || section.signs?.length)
})
// Quem procura um neuma pelo nome encontra a dica de como formá-lo.
const joined = ['pes', 'clivis', 'torculus', 'porrectus', 'scandicus', 'climacus', 'neumas compostos']
const joinHint =
  'Clique várias notas na mesma sílaba para formar pes, clivis, torculus… Para o climacus, use virga e depois inclinatum.'
const hint = computed(() => {
  const text = fold(query.value).trim()
  return text
    ? joined.some((name) => name.includes(text))
    : !props.contextSection && !props.division && open.value.includes('Neumas simples')
})
defineExpose({
  focusSection(name: string) {
    query.value = ''
    showAll.value = false
    if (name !== 'element' && !open.value.includes(name)) open.value = [...open.value, name]
  },
  showSection(name: string) {
    query.value = ''
    if (contextual.value && !filtered.value.some(section => section.name === name)) showAll.value = true
  },
})
function toggle(name: string) {
  open.value = open.value.includes(name)
    ? open.value.filter((item) => item !== name)
    : [...open.value, name]
}
</script>

<template>
  <div class="search">
    <Search /><input
      class="sc-input"
      v-model="query"
      :placeholder="translate('Buscar nas paletas')"
      :aria-label="translate('Buscar nas paletas')"
    /><button
      v-if="query"
      class="sc-btn sc-btn--icon"
      :aria-label="translate('Limpar busca')"
      :title="translate('Limpar busca')"
      @click="query = ''"
    >
      <X />
    </button>
  </div>
  <button v-if="contextual" class="sc-btn" :aria-pressed="showAll" @click="showAll = !showAll">
    {{ translate(showAll ? 'Só ferramentas da seleção' : 'Todas as ferramentas') }}
  </button>
  <slot v-if="contextSection === 'element' && !query && !showAll" name="selection" />
  <div v-if="control?.kind === 'clef' && !query && !showAll" class="shape-guide">
    <label>{{ translate('Linha da clave') }}
      <select class="sc-input" :aria-label="translate('Linha da clave')" :value="control.line"
        :disabled="!canEditControl" @change="emit('replaceSign', clefSign({ ...control, line: Number(($event.target as HTMLSelectElement).value) }))">
        <option v-for="line in staffLines" :key="line" :value="line">{{ line }}</option>
      </select>
    </label>
  </div>
  <div v-if="control?.kind === 'custos' && !query && !showAll" class="shape-guide">
    <label>{{ translate('Custos') }}
      <select class="sc-input" :aria-label="translate('Custos')" :disabled="!canEditControl"
        :value="control.suppressed ? '[nocustos]' : control.pitch ? control.pitch + '+' : 'z0'"
        @change="emit('replaceSign', ($event.target as HTMLSelectElement).value)">
        <option value="z0">{{ translate('Automático') }}</option>
        <option value="[nocustos]">{{ translate('Oculto') }}</option>
        <option v-for="pitch in positions.slice(0, 2 * staffLines + 5)" :key="pitch" :value="pitch + '+'">{{ pitch }}</option>
      </select>
    </label>
  </div>
  <section v-for="section in filtered" :key="section.name" :data-section="section.name">
    <button
      class="heading"
      @click="toggle(section.name)"
      :aria-expanded="!!query || open.includes(section.name)"
    >
      <ChevronRight :class="{ expanded: query || open.includes(section.name) }" /><component
        :is="sectionIcons[section.name]"
        class="icon"
      />{{ translate(section.name) }}
    </button>
    <div v-if="beginner && canInsert && section.name === 'Neumas simples' && (query || open.includes(section.name))"
      class="shape-guide">
      <span role="status">{{ changing && note
        ? translate(notes.length > 1 ? 'O próximo clique muda a forma de todas as notas selecionadas.' : 'O próximo clique muda a forma da nota selecionada.')
        : translate('Escolha uma forma e clique na pauta para inserir uma nota.') }}</span>
      <button v-if="changing && note" type="button" class="sc-btn sc-btn--elevated"
        data-action-id="notation.insert" @click="emit('insertNotes')">{{ translate('Inserir notas') }}</button>
    </div>
    <div
      class="grid"
      v-if="query || open.includes(section.name)"
      :class="{ bars: section.name === 'Divisões' }"
    >
      <button
        v-for="[action, label, path] in section.tools"
        :key="action"
        :disabled="barSign(action) || controlSign(action) ? !canEditControl : simple(action) ? !canInsert : !note"
        :aria-pressed="simple(action) ? tool === action || current(action) : held(action)"
        :class="{ active: tool === action || current(action) || held(action) }"
        :title="
          simple(action)
            ? insertTitle(action, label)
            : markTitle(action, label)
        "
        :draggable="true"
        @dragstart="begin($event, action)"
        @dragend="$emit('dropEnd')"
        @click="choose(action, $event.shiftKey)"
      >
        <svg viewBox="-20 -16 40 32" width="36" height="28">
          <path
            v-if="section.name.startsWith('Divisões')"
            d="M-13-10h26M-13-3h26M-13 4h26M-13 11h26"
            stroke="currentColor"
            stroke-opacity=".45"
          />
          <Clef
            v-if="action === 'c' || action === 'f' || action === 'cb' || action === 'fb'"
            :clef="{
              kind: 'clef',
              key: action.startsWith('f') ? 'f' : 'c',
              line: 1,
              flat: action.endsWith('b'),
            }"
            transform="translate(0 -5) scale(.067)"
          />
          <text
            v-else-if="action in pitchedSigns"
            class="greciliae"
            text-anchor="middle"
            y="4"
            font-size="44"
          >
            {{
              action === 'manualCustos'
                ? custos.up
                : accidentals[pitchedSigns[action as keyof typeof pitchedSigns]]
            }}
          </text>
          <path
            v-else-if="path"
            :d="path"
            fill="currentColor"
            stroke="currentColor"
            stroke-width="1.9"
          />
          <g
            v-else
            :transform="
              (action === 'virga' ? 'translate(0 -6)' : '') + 'scale(' + 50 / fontSize + ')'
            "
          >
            <Glyph :shape="simpleShapes[action as keyof typeof simpleShapes]" />
          </g>
        </svg>
        {{ translate(label) }}
      </button>
      <button
        v-for="[sign, label] in section.signs"
        :key="sign"
        :disabled="unavailable(sign)"
        :aria-pressed="signed(sign)"
        :class="{ active: signed(sign) }"
        :title="signTitle(sign, label)"
        @click="emit('mark', sign)"
      >
        <svg viewBox="-20 -16 40 32" width="36" height="28">
          <g :transform="'scale(' + 50 / fontSize + ')'">
            <Glyph shape="Punctum" :tail="tails[sign]" :hollow="sign === 'r' || sign === 'r0'" />
          </g>
          <path
            v-if="strokes[sign]"
            :d="strokes[sign]"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
          />
        </svg>
        {{ translate(label) }}
      </button>
    </div>
    <p v-if="!beginner && changing && note && section.name === 'Neumas simples' && (query || open.includes(section.name))" class="hint">
      {{ translate('Para inserir, tecle Esc antes ou use Shift + clique.') }}
    </p>
    <p v-else-if="hint && !changing && section.name === 'Neumas simples'" class="hint">{{ joinHint }}</p>
  </section>
  <p v-if="hint && !filtered.some((s) => s.name === 'Neumas simples')" class="hint">
    {{ joinHint }}
  </p>
  <p v-else-if="!filtered.length && (query || showAll || (!control && contextSection !== 'element'))" class="sc-empty">{{ translate('Nenhum símbolo encontrado.') }}</p>
</template>

<style scoped>
.shape-guide {
  display: grid;
  justify-items: start;
  gap: 6px;
  padding: 8px 10px;
  margin: 0 10px 6px;
  border-left: 3px solid var(--rubric);
  background: var(--rubric-wash);
  font-size: 13px;
  line-height: 1.3;
}
.search {
  position: relative;
  margin: 4px 10px 8px;
}
.search > svg {
  position: absolute;
  left: 9px;
  top: 7px;
  color: var(--ink-muted);
  pointer-events: none;
}
.search .sc-input {
  width: 100%;
  height: 30px;
  padding: 0 32px;
  font-size: 13px;
}
.search button {
  position: absolute;
  right: 0;
  top: 0;
}
.heading {
  width: 100%;
  height: 32px;
  padding: 0 12px;
  color: var(--ink-soft);
  font-size: 13px;
  font-weight: 600;
  justify-content: flex-start;
  border-radius: 0;
}
.heading .icon {
  color: var(--ink-soft);
}
.heading svg:first-child {
  color: var(--ink-muted);
  transition: transform var(--dur) var(--ease);
}
.heading .expanded {
  transform: rotate(90deg);
}
.grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 6px;
  margin: 2px 12px 12px;
}
.hint {
  margin: 0 12px 12px;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}
.bars {
  grid-template-columns: repeat(4, 1fr);
}
.grid button {
  flex-direction: column;
  font-size: 12px;
  line-height: 14px;
  color: var(--ink-soft);
  background: var(--piece);
  box-shadow: var(--piece-shadow);
  min-width: 0;
  padding: 0 1px;
  height: 60px;
  gap: 2px;
}
.grid button.active {
  color: var(--rubric-soft);
  background: var(--rubric-wash);
  box-shadow: 0 0 0 1.5px var(--rubric);
}
.grid svg {
  color: var(--ink);
}
.grid .active svg {
  color: inherit;
}
</style>
