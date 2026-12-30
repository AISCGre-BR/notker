<script setup lang="ts">
import { computed } from 'vue'
import { shapeNabc, type Tradition } from './nabc'
const props = defineProps<{ font: Tradition; code: string }>()
const run = computed(() => shapeNabc(props.code, props.font, 30))
</script>
<template>
  <svg
    :viewBox="
      [
        run.left - 2,
        run.top - 2,
        Math.max(4, run.right - run.left + 4),
        Math.max(4, run.bottom - run.top + 4),
      ].join(' ')
    "
    width="60"
    height="36"
    aria-hidden="true"
  >
    <text
      v-for="(sign, i) in run.signs"
      :key="i"
      :x="sign.x"
      :y="sign.y"
      :font-family="font"
      font-size="30"
      fill="currentColor"
    >
      {{ sign.char }}
    </text>
  </svg>
</template>
