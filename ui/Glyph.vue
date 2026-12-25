<script setup lang="ts">
import { baseline, fontSize, repeatStep, singleSign } from './greciliae'

import type { Liquescence, Orientation } from './model'
defineProps<{
  transform?: string
  shape: string
  position?: string
  orientation?: Orientation
  tail?: Liquescence | null
}>()
</script>

<template>
  <text
    v-for="i in shape.startsWith('Tri') ? 3 : /^(Bi|Di)/.test(shape) ? 2 : 1"
    :key="i"
    :transform="transform"
    class="greciliae"
    :font-size="fontSize"
    :x="(i - 1) * repeatStep"
    :y="baseline"
    text-anchor="middle"
    >{{ singleSign(shape, orientation, tail, position) }}</text
  >
</template>
