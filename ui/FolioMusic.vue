<script setup lang="ts">
import type { Engraving } from './engraving'
import type { FolioMusic } from './folio'
import Sheet from './Sheet.vue'
defineProps<{ fragment: FolioMusic; engraving: Engraving }>()
</script>

<template>
  <svg
    xmlns="http://www.w3.org/2000/svg"
    class="folio-music"
    :width="fragment.widthMm + 'mm'"
    :height="fragment.heightMm + 'mm'"
    :viewBox="'0 0 ' + fragment.sheet.width + ' ' + fragment.sheet.height"
    :data-occurrence="fragment.occurrence"
    :data-first-system="fragment.first"
    :data-end-system="fragment.end"
    :data-groups="fragment.groups.join(',')"
  >
    <Sheet
      :score="fragment.score"
      :engraving="engraving"
      :print-layout="fragment.sheet"
      :maestro="fragment.marks"
      :selected="-1"
      :zoom="100"
      :inspect="false"
    />
  </svg>
</template>

<style scoped>
.folio-music {
  display: block;
  break-inside: avoid;
  page-break-inside: avoid;
}
.folio-music :deep(.sheet) {
  background: transparent;
  box-shadow: none;
  margin: 0;
}
</style>
