<script setup lang="ts">
import { computed, ref } from 'vue'
import { ChevronRight, Search, X } from '@lucide/vue'
import Clef from './Clef.vue'
import Glyph from './Glyph.vue'
import { fold } from './actions'
import { barLabels, pitchedLabels, pitchedSigns, shapeLabels } from './summary'
import { accidentals, custos, fontSize } from './greciliae'
import { simpleShapes, type Action, type Note, tools, type Tool as InsertionTool } from './model'

const props = defineProps<{ note?: Note; tool?: InsertionTool; canInsert: boolean }>()
const emit = defineEmits<{
  edit: [action: Action]
  drag: [action: Action]
  dropEnd: []
  tool: [shape?: InsertionTool]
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
function choose(action: Action, replace: boolean) {
  if (simple(action) && !(replace && props.note && action in simpleShapes)) {
    emit('tool', props.tool === action ? undefined : action)
  } else {
    emit('tool', undefined)
    emit('edit', action)
  }
}
type Tool = [Action, string, string?]
const sections: { name: string; tools: Tool[] }[] = [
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
      ['horizontal', 'Episema H.', 'M-5-3H5V6H-5Z M-7-9H7'],
      ['vertical', 'Episema V.', 'M-5-6H5V3H-5Z M0 6V12'],
    ],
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
      ['break', 'Quebra', 'M12-10V3H-10L-4-3M-10 3L-4 9'],
    ],
  },
]
const query = ref('')
const collapsed = ref(new Set<string>())
const filtered = computed(() => {
  const match = (s: string) => fold(s).includes(fold(query.value).trim())
  return sections
    .map((section) => ({
      ...section,
      tools: section.tools.filter(([, label]) => match(label) || match(section.name)),
    }))
    .filter((section) => section.tools.length)
})
// Quem procura um neuma pelo nome encontra a dica de como formá-lo.
const joined = ['pes', 'clivis', 'torculus', 'porrectus', 'scandicus', 'climacus', 'neumas compostos']
const joinHint =
  'Clique várias notas na mesma sílaba para formar pes, clivis, torculus… Para o climacus, use virga e depois inclinatum.'
const hint = computed(() => {
  const text = fold(query.value).trim()
  return text
    ? joined.some((name) => name.includes(text))
    : !collapsed.value.has('Neumas simples')
})
function toggle(name: string) {
  if (collapsed.value.has(name)) collapsed.value.delete(name)
  else collapsed.value.add(name)
}
</script>

<template>
  <div class="search">
    <Search /><input
      class="sc-input"
      v-model="query"
      placeholder="Buscar nas paletas"
      aria-label="Buscar nas paletas"
    /><button
      v-if="query"
      class="sc-btn sc-btn--icon"
      aria-label="Limpar busca"
      title="Limpar busca"
      @click="query = ''"
    >
      <X />
    </button>
  </div>
  <section v-for="section in filtered" :key="section.name">
    <button
      class="heading"
      @click="toggle(section.name)"
      :aria-expanded="!!query || !collapsed.has(section.name)"
    >
      <ChevronRight :class="{ expanded: query || !collapsed.has(section.name) }" />{{
        section.name
      }}
    </button>
    <div
      class="grid"
      v-if="query || !collapsed.has(section.name)"
      :class="{ bars: section.name === 'Divisões' }"
    >
      <button
        v-for="[action, label, path] in section.tools"
        :key="action"
        :disabled="simple(action) ? !canInsert : !note"
        :aria-pressed="simple(action) ? tool === action : undefined"
        :class="{
          active:
            tool === action ||
            (action === 'mora' && note?.mora) ||
            (action === 'horizontal' && note?.horizontal) ||
            (action === 'vertical' && note?.vertical),
        }"
        :title="
          simple(action)
            ? 'Inserir ' +
              label +
              (note && action in simpleShapes
                ? ' · Shift + clique para alterar a nota selecionada'
                : '')
            : note
              ? label
              : 'Selecione uma nota'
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
            v-if="action === 'c' || action === 'f' || action === 'cb'"
            :clef="{
              kind: 'clef',
              key: action === 'f' ? 'f' : 'c',
              line: 1,
              flat: action === 'cb',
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
        {{ label }}
      </button>
    </div>
    <p v-if="hint && section.name === 'Neumas simples'" class="hint">{{ joinHint }}</p>
  </section>
  <p v-if="hint && !filtered.some((s) => s.name === 'Neumas simples')" class="hint">
    {{ joinHint }}
  </p>
  <p v-else-if="!filtered.length" class="sc-empty">Nenhum símbolo encontrado.</p>
</template>

<style scoped>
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
.heading svg {
  color: var(--ink-muted);
  transition: transform var(--dur) var(--ease);
}
.expanded {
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
