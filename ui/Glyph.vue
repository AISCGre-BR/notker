<script setup lang="ts">
import { baseline, fontSize, hollowInk, repeatStep, singleSign } from './greciliae'

import type { Liquescence, Orientation } from './model'
defineProps<{
  transform?: string
  shape: string
  position?: string
  orientation?: Orientation
  tail?: Liquescence | null
  hollow?: boolean
}>()
</script>

<template>
  <text
    v-for="i in shape.startsWith('Tri') ? 3 : /^(Bi|Di)/.test(shape) ? 2 : 1"
    :key="i"
    :transform="transform"
    class="greciliae"
    v-bind="hollow ? hollowInk : {}"
    :font-size="fontSize"
    :x="(i - 1) * repeatStep"
    :y="baseline"
    text-anchor="middle"
    >{{ singleSign(shape, orientation, tail, position) }}</text
  >
</template>
