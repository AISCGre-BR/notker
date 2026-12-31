<script setup lang="ts">
import { circlePath, drawingPath, type MaestroDraft } from './maestro'
defineProps<{mark: MaestroDraft; unit: number}>()
</script>
<template>
  <g :data-maestro-mark="mark.note" pointer-events="none">
    <path v-if="mark.shape.type === 'circle'" :d="circlePath(unit)" fill="none" :stroke="mark.color" :stroke-width="unit*.14"/>
    <text v-else-if="mark.shape.type === 'text'" :x="mark.shape.at[0]*unit/100" :y="mark.shape.at[1]*unit/100"
      :font-size="unit*1.35" font-style="italic" :fill="mark.color">{{ mark.shape.text }}</text>
    <path v-else :d="drawingPath(mark.shape.points, unit)" fill="none" :stroke="mark.color" :stroke-width="unit*.14"
      stroke-linecap="round" stroke-linejoin="round"/>
  </g>
</template>
