<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, nextTick, onMounted, ref } from 'vue'
import { plainText, type Score } from './model'
const props = defineProps<{ score: Score; group: number; busy: boolean; notice: string }>()
const emit = defineEmits<{ close: []; save: [group: number, comments: string[]]; go: [group: number] }>()
const field = ref<HTMLTextAreaElement>()
const current = ref(props.group)
const original = () => props.score.groups[current.value]?.comments.join('\n') ?? ''
const text = ref(original())
const changed = computed(() => text.value !== original())
const name = (index: number) =>
  plainText(props.score.groups[index]?.lyric ?? '') || 'grupo ' + (index + 1)
const others = computed(() =>
  props.score.groups.flatMap((group, index) =>
    group.comments.length && index !== current.value
      ? [{ index, text: group.comments.join(' · ') }]
      : [],
  ),
)
const error = ref('')
/** Um clique fora só fecha a janela se nada foi mudado nela. */
function leave() {
  if (changed.value) error.value = translate('Há mudanças não aplicadas. Use Aplicar ou Cancelar.')
  else emit('close')
}
async function open(index: number) {
  current.value = index
  text.value = original()
  emit('go', index)
  await nextTick()
  field.value?.focus()
}
function save() {
  const lines = text.value.split('\n').map((line) => line.trim())
  emit('save', current.value, lines.filter(Boolean))
}
onMounted(() => field.value?.focus())
</script>

<template>
  <div class="overlay sc-backdrop" @pointerdown.self="leave" @keydown.esc.stop="emit('close')">
    <form v-dialog
      class="sc-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="comment-title"
      @submit.prevent="save"
      @keydown.ctrl.enter.prevent="save"
    >
      <h2 id="comment-title" class="sc-dialog__title">{{ translate('Comentário em “') }}{{ name(current) }}”</h2>
      <div class="dialog-body">
        <label class="sc-field">
          <span>{{ translate('Texto, um comentário por linha') }}</span>
          <textarea
            ref="field"
            v-model="text"
            class="sc-textarea"
            rows="4"
            :disabled="busy"
            :placeholder="translate('Ex.: conferir com o manuscrito')"
          />
        </label>
        <small>{{ translate('Aparece como um balão no editor. Não sai na impressão nem na exportação.') }}</small>
        <section v-if="others.length" :aria-label="translate('Outros comentários')">
          <h3>{{ translate('Outros comentários da peça') }}</h3>
          <ul class="sc-list">
            <li v-for="item in others" :key="item.index">
              <button
                type="button"
                class="sc-list__row"
                :disabled="changed"
                :title="changed ? translate('Aplique ou cancele a mudança atual antes') : undefined"
                @click="open(item.index)"
              >
                <b class="sc-list__name">{{ name(item.index) }}</b>
                <span class="sc-list__date">{{ item.text }}</span>
              </button>
            </li>
          </ul>
        </section>
      </div>
      <p v-if="error || notice" class="alert" role="alert">{{ error || notice }}</p>
      <div class="sc-dialog__actions">
        <button
          v-if="original()"
          type="button"
          class="sc-btn sc-btn--danger"
          :disabled="busy"
          @click="emit('save', current, [])"
        >
          {{ translate('Excluir comentário') }}
        </button>
        <span class="sc-spacer" />
        <button type="button" class="sc-btn sc-btn--elevated" @click="emit('close')">{{ translate('Cancelar') }}</button>
        <button class="sc-btn sc-btn--filled" :disabled="busy || !changed">{{ translate('Aplicar') }}</button>
      </div>
    </form>
  </div>
</template>

<style scoped>
h3 {
  margin: 4px 0;
  color: var(--ink-soft);
  font-size: 13px;
  font-weight: 600;
}
.sc-list {
  max-height: 24vh;
  overflow: auto;
  margin: 0;
  padding: 0;
}
.sc-list__row {
  width: 100%;
  border: 0;
  background: transparent;
  color: inherit;
  text-align: left;
}
.sc-list__date {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
