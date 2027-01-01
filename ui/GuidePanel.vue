<script lang="ts">
export type Guide = 'tutorial' | 'manual'
</script>
<script setup lang="ts">
import { t as translate } from './i18n'
import { X } from '@lucide/vue'
import { computed, nextTick, ref, watch } from 'vue'
import { renderGuide } from './guide'
import tutorial from '../docs/tutorial.md?raw'
import manual from '../docs/manual.md?raw'

const guide = defineModel<Guide>({ required: true })
const emit = defineEmits<{ close: [] }>()
const files = import.meta.glob<string>('../docs/tutorial/*.png', {
  eager: true,
  query: '?url',
  import: 'default',
})
const images = Object.fromEntries(
  Object.entries(files).map(([path, url]) => [path.replace('../docs/', ''), url]),
)
const sources = { tutorial, manual }
const html = computed(() => renderGuide(sources[guide.value], images))
const content = ref<HTMLElement>()

function show(anchor: string) {
  const target = anchor && content.value?.querySelector('#' + CSS.escape(anchor))
  if (target) target.scrollIntoView({ block: 'start' })
  else content.value?.scrollTo(0, 0)
}
watch(guide, async () => {
  await nextTick()
  show('')
})
// Um link comum trocaria a página do app inteiro.
async function follow(event: MouseEvent) {
  const link = (event.target as Element).closest('a')
  if (!link) return
  event.preventDefault()
  const [file, anchor = ''] = (link.getAttribute('href') ?? '').split('#')
  if (file) guide.value = file === 'manual.md' ? 'manual' : 'tutorial'
  await nextTick()
  await nextTick()
  show(decodeURIComponent(anchor))
}
</script>

<template>
  <div class="guide sc-panel" role="complementary" :aria-label="translate('Ajuda')">
    <div class="sc-panel__head">
      <div class="sc-seg">
        <button :aria-pressed="guide === 'tutorial'" @click="guide = 'tutorial'">Tutorial</button>
        <button :aria-pressed="guide === 'manual'" @click="guide = 'manual'">{{ translate('Manual') }}</button>
      </div>
      <button
        class="sc-btn sc-btn--icon"
        :aria-label="translate('Fechar ajuda')"
        :title="translate('Fechar ajuda')"
        @click="emit('close')"
      >
        <X />
      </button>
    </div>
    <!-- Os textos são os do repositório, incorporados na compilação. Com o foco aqui, as
         teclas rolam ou copiam o texto em vez de editar a pauta. -->
    <div ref="content" class="content" tabindex="0" @keydown.stop @click="follow" v-html="html" />
  </div>
</template>

<style scoped>
.guide {
  flex: 0 0 min(42%, 520px);
  margin: 12px 12px 12px 0;
  display: flex;
  flex-direction: column;
}
.sc-panel__head {
  flex: none;
  justify-content: space-between;
}
.content {
  flex: 1;
  overflow: auto;
  padding: 4px 18px 24px;
  border-top: 1px solid var(--rule-soft);
  line-height: 1.55;
  user-select: text;
}
.content :deep(:is(h1, h2, h3)) {
  font-family: var(--font-serif);
  line-height: 1.25;
  margin: 1.4em 0 0.5em;
}
.content :deep(h1) {
  font-size: 23px;
  margin-top: 0.6em;
}
.content :deep(h2) {
  font-size: 18px;
}
.content :deep(h3) {
  font-size: 15px;
}
.content :deep(:is(ul, ol)) {
  padding-left: 22px;
}
.content :deep(a) {
  color: var(--rubric);
}
.content :deep(img) {
  max-width: 100%;
  border: 1px solid var(--rule-soft);
  border-radius: var(--radius-sm);
}
.content :deep(table) {
  width: 100%;
  border-collapse: collapse;
}
.content :deep(:is(th, td)) {
  padding: 6px 8px;
  border-bottom: 1px solid var(--rule-soft);
  text-align: left;
  vertical-align: top;
}
.content :deep(code) {
  font-family: var(--font-mono);
  font-size: 0.86em;
}
.content :deep(pre) {
  overflow: auto;
  padding: 10px;
  border: 1px solid var(--rule-soft);
  border-radius: var(--radius-sm);
}
.content :deep(blockquote) {
  margin: 1em 0;
  padding-left: 12px;
  border-left: 3px solid var(--rule-strong);
  color: var(--ink-soft);
}
</style>
