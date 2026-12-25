<script setup lang="ts">
import { accidentals, baseline, clefs, clefWidth, fontSize, lineGap } from './greciliae'
import type { Clef } from './model'
defineProps<{ clef: Clef }>()
</script>

<template>
  <g class="greciliae" :font-size="fontSize" text-anchor="middle">
    <text :y="baseline + lineGap / 2">{{ clefs[clef.key] }}</text>
    <text
      v-if="clef.flat"
      :x="clefWidth(clef.key) / 2 + lineGap / 2"
      :y="baseline + (clef.key === 'c' ? lineGap / 2 : -lineGap)"
    >
      {{ accidentals.x }}
    </text>
  </g>
</template>
