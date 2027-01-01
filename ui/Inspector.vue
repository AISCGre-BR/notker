<script setup lang="ts">
import { t as translate } from './i18n'
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from 'vue'
import type { layout } from './layout'
import type { Score } from './model'

const props = defineProps<{ svg: SVGSVGElement; sheet: ReturnType<typeof layout>; score: Score }>()
type Box = {
  id: number
  label: string
  depth: number
  element: SVGGraphicsElement
  bounds: { x: number; y: number; width: number; height: number }
  data: unknown
}
const boxes = shallowRef<Box[]>([])
const tree = ref<HTMLElement>()
const hovered = ref<number>()
const selected = ref<number>()
const active = computed(() => boxes.value[hovered.value ?? selected.value ?? -1])
const colors = ['#8662bc', '#0073ce', '#008567']

function measure() {
  const root = props.svg
  const inverse = root.getCTM()?.inverse()
  if (!inverse) return
  const columns = new Map(
    props.sheet.systems.flatMap((row) => row.columns.map((col) => [col.index, col] as const)),
  )
  const result: Box[] = []
  const depths = new Map<Element, number>()
  for (const element of root.querySelectorAll<SVGGraphicsElement>('[data-box]')) {
    // Um neuma composto compartilha o desenho, mas cada nota tem seu próprio alvo.
    const geometry = element.hasAttribute('data-glyph')
      ? (element.querySelector<SVGRectElement>('.hit') ?? element)
      : element
    const matrix = geometry.getCTM()
    if (!matrix) continue
    // Remova a escala do viewBox, mantendo a compressão de grupos extensos.
    const offset = inverse.multiply(matrix)
    const { x, y, width, height } = geometry.getBBox()
    const parent = element.parentElement?.closest('[data-box]')
    const depth = parent ? (depths.get(parent) ?? 0) + 1 : 0
    depths.set(element, depth)
    const group = Number(element.closest('[data-group]')?.getAttribute('data-group') ?? NaN)
    const column = columns.get(group)
    const glyph = column?.glyphs[Number(element.dataset.glyph)]
    // getBBox ignora o traço das barras verticais.
    const stroke =
      width === 0
        ? Number((element.querySelector('path') ?? element).getAttribute('stroke-width'))
        : 0
    const bounds = {
      x: (x - stroke / 2) * offset.a + offset.e,
      y: y * offset.d + offset.f,
      width: (width + stroke) * offset.a,
      height: height * offset.d,
    }
    result.push({
      id: result.length,
      element,
      bounds,
      depth,
      label: element.dataset.box!,
      data: glyph ??
        props.score.groups[group] ?? {
          tag: element.tagName,
          transform: element.getAttribute('transform'),
        },
    })
  }
  boxes.value = result
}
onMounted(() => {
  measure()
  document.fonts.addEventListener('loadingdone', measure)
})
onUnmounted(() => document.fonts.removeEventListener('loadingdone', measure))
watch(
  () => props.sheet,
  () => {
    selected.value = hovered.value = undefined
    measure()
  },
  { flush: 'post' },
)

function pick(box: Box, fromSheet: boolean) {
  selected.value = box.id
  const target = fromSheet ? tree.value?.children[box.id] : box.element
  target?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}
</script>

<template>
  <Teleport to="#inspector">
    <div class="sc-panel__head"><h2 class="sc-panel__title">{{ translate('Inspetor') }}</h2></div>
    <div class="tree" ref="tree" @mouseleave="hovered = undefined">
      <button
        v-for="box in boxes"
        :key="box.id"
        :style="{ paddingLeft: 10 + box.depth * 14 + 'px' }"
        :aria-pressed="selected === box.id"
        :class="{ preview: hovered === box.id }"
        @mouseenter="hovered = box.id"
        @focus="hovered = box.id"
        @blur="hovered = undefined"
        @click="pick(box, false)"
      >
        <i :style="{ background: colors[box.depth] }"></i>{{ box.label }}
      </button>
    </div>
    <section>
      <template v-if="active">
        <strong>{{ active.label }}</strong>
        <div class="metrics">
          <span v-for="(value, key) in active.bounds" :key="key"
            >{{ key }} {{ value.toFixed(2) }}</span
          >
        </div>
        <pre>{{ JSON.stringify(active.data, null, 2) }}</pre>
      </template>
      <p v-else>
        {{ translate('Passe o mouse para visualizar ou clique para fixar um elemento. Medidas em unidades SVG.') }}
      </p>
    </section>
  </Teleport>
  <Teleport :to="svg">
    <g pointer-events="all" cursor="crosshair" @mouseleave="hovered = undefined">
      <rect
        v-for="box in boxes"
        :key="box.id"
        v-bind="box.bounds"
        vector-effect="non-scaling-stroke"
        :stroke="colors[box.depth]"
        stroke-opacity=".65"
        fill="transparent"
        @mouseenter="hovered = box.id"
        @click="pick(box, true)"
      />
      <rect
        v-if="active"
        v-bind="active.bounds"
        pointer-events="none"
        vector-effect="non-scaling-stroke"
        stroke="#e15a00"
        stroke-width="2"
        fill="#ff9800"
        fill-opacity=".19"
      />
    </g>
  </Teleport>
</template>

<style scoped>
.tree,
section {
  overflow: auto;
  flex: 1;
  min-height: 0;
}
.tree button {
  display: flex;
  width: 100%;
  justify-content: start;
  white-space: nowrap;
  height: 26px;
  font: 12px var(--font-mono);
  border-radius: 0;
}
.tree button[aria-pressed='true'] {
  color: var(--rubric-soft);
  background: var(--rubric-wash);
}
.tree button.preview {
  box-shadow: inset 3px 0 var(--orpiment);
  background-color: var(--ink-wash);
}
i {
  width: 8px;
  height: 8px;
  flex: none;
}
section {
  border-top: 1px solid var(--rule-soft);
  padding: 12px;
  flex: 0 1 40%;
  user-select: text;
  overflow-wrap: anywhere;
}
.metrics {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 6px;
  color: var(--ink-soft);
  margin-top: 10px;
  font: 12px var(--font-mono);
}
pre {
  white-space: pre-wrap;
  font-size: 12px;
}
</style>
