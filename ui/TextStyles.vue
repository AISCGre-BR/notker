<script setup lang="ts">
// Fonte, tamanho em pontos e cor de cada texto, no painel Aparência e nos diálogos.
import { computed, onMounted, ref } from 'vue'
import { sliders, type Engraving } from './engraving'
import { textFonts } from './fonts'
import { paperWidth, pixelBases } from './layout'
import FontPicker from './FontPicker.vue'
import { loadSystemFont, systemFonts } from './systemFonts'
import { textStyles, type TextRole } from './textStyles'

const props = defineProps<{ roles: readonly TextRole[]; lines?: number; wide?: boolean }>()
const style = defineModel<Engraving>({ required: true })
const texts = computed(() => props.roles.map((role) => textStyles[role]))
type Text = (typeof textStyles)[TextRole]
const bases = computed(() => pixelBases(style.value, props.lines ?? 4))
const installed = ref<string[]>([])
const loading = ref(false)
const error = ref('')
onMounted(async () => {
  try {
    installed.value = await systemFonts()
  } catch {
    error.value = 'Não foi possível listar as fontes do sistema.'
  }
})
async function pickFont(name: string, key: Text['font']) {
  error.value = ''
  loading.value = true
  try {
    if (!textFonts.includes(name)) await loadSystemFont(name)
    style.value[key] = name
  } catch (e) {
    error.value = typeof e === 'string' ? e : `Não foi possível usar a fonte ${name}.`
  } finally {
    loading.value = false
  }
}
const pointsPerPixel = (210 / 25.4) * (72 / paperWidth)
const points = (key: Text['size'], percent = style.value[key]) =>
  Number((((percent * bases.value[key]) / 100) * pointsPerPixel).toFixed(1))
const range = (key: Text['size']) => sliders.find((slider) => slider[0] === key)!
function resize(event: Event, key: Text['size']) {
  const field = event.target as HTMLInputElement
  const [, , min, max] = range(key)
  if (Number.isFinite(field.valueAsNumber)) {
    const percent = (field.valueAsNumber / pointsPerPixel / bases.value[key]) * 100
    style.value[key] = Math.min(max, Math.max(min, Math.round(percent * 100) / 100))
  }
  field.value = String(points(key))
}
</script>

<template>
  <div class="text-styles dense" :class="{ wide }">
    <div
      v-for="text in texts"
      :key="text.size"
      class="text"
      :class="{ long: text.label.length > 12 }"
      role="group"
      :aria-label="text.label"
    >
      <b>{{ text.label }}</b>
      <FontPicker
        :label="'Fonte: ' + text.label"
        :font="style[text.font]"
        :installed="installed"
        :disabled="loading"
        @pick="pickFont($event, text.font)"
      />
      <span class="measure">
        <input
          type="number"
          step="0.5"
          :min="points(text.size, range(text.size)[2])"
          :max="points(text.size, range(text.size)[3])"
          :value="points(text.size)"
          :aria-label="'Tamanho: ' + text.label + ', em pontos'"
          @change="resize($event, text.size)"
          @keydown.enter.prevent="($event.target as HTMLInputElement).blur()"
        />pt
        <input v-model="style[text.color]" type="color" :aria-label="'Cor: ' + text.label" />
      </span>
    </div>
    <p v-if="error" class="alert" role="alert">{{ error }}</p>
  </div>
</template>

<style scoped>
.text {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 6px;
  padding: 6px 0;
}
b {
  flex: 0 0 62px;
  font-size: 12px;
  font-weight: 600;
}
.long > b {
  flex-basis: 100%;
}
.measure {
  display: flex;
  flex: 1 0 100%;
  order: 1;
  align-items: center;
  gap: 4px;
  padding-left: 68px;
  font-size: 12px;
}
.long .measure {
  padding-left: 0;
}
.measure input[type='number'] {
  width: 62px;
}
.measure input[type='color'] {
  width: 44px;
  height: 24px;
  margin-left: auto;
  padding: 2px;
  background: var(--surface);
  border: 1px solid var(--rule);
  border-radius: var(--radius-sm);
}
.wide .text {
  padding: 3px 0;
}
.wide .measure {
  flex: none;
  order: 0;
  padding: 0;
}
.wide :deep(.list) {
  order: 1;
  margin: 0;
}
.wide .measure input[type='color'] {
  margin-left: 6px;
}
</style>
