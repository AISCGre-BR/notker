<script setup lang="ts">
import { computed, ref } from 'vue'
import { ChevronRight, Search, X } from '@lucide/vue'
import Clef from './Clef.vue'
import Glyph from './Glyph.vue'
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
    name: 'Neumas compostos',
    tools: [
      ['pes', 'Pes', 'M-10 2H0V11H-10Z M0 6V-9H10V0H0'],
      ['clivis', 'Clivis', 'M-10 6V-10H0V0H-10 M0-6V10H10V1H0'],
      ['torculus', 'Torculus', 'M-15 2H-5V11H-15Z M-5 7V-9H5V0H-5 M5-6V10H15V1H5'],
      ['porrectus', 'Porrectus', 'M-14 8V-10Q-4-8 5 4V-9H15V0H5V11Q-3 2-14 0Z'],
      ['scandicus', 'Scandicus', 'M-15 4H-6V12H-15Z M-5-3H4V5H-5Z M5-10H14V8V-2H5Z'],
      ['climacus', 'Climacus', 'M-14-10H-5V9V-2H-14Z M-3 1 2-4 7 1 2 6Z M6 8 11 3 16 8 11 13Z'],
    ],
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
  const match = (s: string) => s.toLowerCase().includes(query.value.toLowerCase().trim())
  return sections
    .map((section) => ({
      ...section,
      tools: section.tools.filter(([, label]) => match(label) || match(section.name)),
    }))
    .filter((section) => section.tools.length)
})
function toggle(name: string) {
  if (collapsed.value.has(name)) collapsed.value.delete(name)
  else collapsed.value.add(name)
}
</script>

<template>
  <div class="search">
    <Search :size="16" /><input
      v-model="query"
      placeholder="Buscar nas paletas"
      aria-label="Buscar nas paletas"
    /><button v-if="query" @click="query = ''" title="Limpar busca"><X :size="14" /></button>
  </div>
  <section v-for="section in filtered" :key="section.name">
    <button
      class="heading"
      @click="toggle(section.name)"
      :aria-expanded="!!query || !collapsed.has(section.name)"
    >
      <ChevronRight :size="15" :class="{ expanded: query || !collapsed.has(section.name) }" />{{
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
  </section>
  <p v-if="!filtered.length" class="muted">Nenhum símbolo encontrado.</p>
</template>

<style scoped>
.search {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 14px;
  padding: 0 9px;
  height: 32px;
  border: 1px solid #43464d;
  border-radius: 5px;
  background: #212328;
  color: #a6abb5;
}
.search input {
  flex: 1;
  min-width: 0;
  border: none;
  outline: none;
  background: transparent;
  color: inherit;
  font-size: 12px;
}
.search input::placeholder {
  color: #9ba0ab;
}
.search:focus-within {
  border-color: var(--blue);
}
section {
  border-bottom: 1px solid var(--line);
  padding-bottom: 5px;
}
.heading {
  width: 100%;
  height: 37px;
  gap: 7px;
  padding: 0 14px;
  font-size: 13px;
  font-weight: 600;
  justify-content: flex-start;
}
.heading svg {
  color: #aab0bb;
}
.expanded {
  transform: rotate(90deg);
}
.grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 5px;
  margin: 2px 13px 10px;
}
.bars {
  grid-template-columns: repeat(4, 1fr);
}
.grid button {
  flex-direction: column;
  font-size: 11px;
  color: #d4d6de;
  background: #363940;
  min-width: 0;
  padding: 0 1px;
  height: 57px;
  gap: 3px;
  border: 1px solid #ffffff06;
}
.grid button:hover:not(:disabled) {
  background: #454951;
}
.grid button.active {
  background: #2c4567;
  border-color: #649cf1;
  color: #cddfff;
}
.grid svg {
  color: #f2f3f6;
}
</style>
