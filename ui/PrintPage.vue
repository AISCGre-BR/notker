<script setup lang="ts">
import type { PrintPage } from './pagination'
import type { MaestroDraft } from './maestro'
import type { Score } from './model'
import type { Engraving } from './engraving'
import Sheet from './Sheet.vue'
import { textFamily } from './layout'
defineProps<{ page: PrintPage; engraving: Engraving; marks?: Map<Score, MaestroDraft[]> }>()
</script>
<template>
  <svg
    class="paper"
    xmlns="http://www.w3.org/2000/svg"
    :viewBox="'0 0 ' + page.width + ' ' + page.height"
    :font-family="textFamily(engraving.textFont, true)"
    :fill="engraving.textColor"
  >
    <Sheet
      v-for="(part, i) in page.fragments"
      :key="i"
      :score="part.score"
      :maestro="marks?.get(part.score)"
      :print-layout="part.sheet"
      :engraving="engraving"
      :zoom="100"
      :selected="-1"
      :inspect="false"
    />
    <template v-for="(block, i) in page.blocks" :key="'block' + i">
      <text v-if="block.kind === 'text'" :x="block.x" :y="block.y" :font-size="block.size">{{ block.text }}</text>
      <image v-else :href="block.src" :x="block.x" :y="block.y" :width="block.width" :height="block.height" />
    </template>
    <text
      v-for="(label, i) in page.labels"
      :key="'label' + i"
      :x="label.x"
      :y="label.y"
      :font-size="label.size"
      :text-anchor="label.anchor"
    >
      {{ label.text }}
    </text>
  </svg>
</template>
<style scoped>
@font-face {
  font-family: Junicode;
  src: url('./fonts/Junicode-Regular.otf');
}
.paper {
  background: white;
  pointer-events: none;
  font-kerning: none;
  font-variant-ligatures: none;
}
.paper :deep(.sheet) {
  background: transparent;
  box-shadow: none;
  display: inline;
}
</style>
