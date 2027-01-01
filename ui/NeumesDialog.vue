<script setup lang="ts">
import { vDialog } from './dialog'
import { t as translate } from './i18n'
import { computed, ref, watch } from 'vue'
import { invoke } from './timing'
import { traditions, type Tradition } from './nabc'
import {
  customNeumes,
  setNeumes,
  validateEntries,
  describeNeume,
  matchesNeume,
  neumeCodes,
  isDrawable,
} from './neumeNames'
import NeumeDrawing from './NeumeDrawing.vue'

defineEmits<{ close: [] }>()
const font = ref<Tradition>('gregall')
const query = ref('')
const page = ref(0)
const code = ref(neumeCodes(font.value)[0])
const name = ref('')
const hidden = ref(false)
const message = ref('')
const limit = 16
const results = computed(() =>
  neumeCodes(font.value).filter((c) => matchesNeume(font.value, c, query.value)),
)
const valid = computed(() => code.value.length <= 256 && isDrawable(font.value, code.value))
select(code.value)
const info = computed(() => describeNeume(font.value, code.value.slice(0, 256)))
function select(value: string) {
  code.value = value
  const item = customNeumes.find((e) => e.font === font.value && e.code === value)
  name.value = item?.name ?? ''
  hidden.value = item?.hidden ?? false
  message.value = ''
}
watch([font, query], () => (page.value = 0))
watch(
  results,
  (rows) => (page.value = Math.min(page.value, Math.max(0, Math.ceil(rows.length / limit) - 1))),
)
watch(font, () => select(neumeCodes(font.value)[0]))
function save() {
  try {
    const entries = customNeumes.filter((e) => e.font !== font.value || e.code !== code.value)
    if (name.value.trim() || hidden.value)
      entries.push({
        font: font.value,
        code: code.value,
        name: name.value.trim(),
        hidden: hidden.value,
      })
    setNeumes(entries)
    page.value = 0
    message.value = translate('Salvo')
  } catch (error) {
    message.value = String(error)
  }
}
async function transfer(write: boolean) {
  try {
    const data = await invoke<string | null>('neume_file', {
      data: write ? JSON.stringify(customNeumes, null, 2) : null,
    })
    if (data === null) return
    if (write) {
      message.value = translate('Catálogo exportado')
      return
    }
    const entries = validateEntries(JSON.parse(data))
    const merged = new Map([...customNeumes, ...entries].map((e) => [e.font + ':' + e.code, e]))
    setNeumes([...merged.values()])
    select(code.value)
    message.value = entries.length + ' entradas importadas'
  } catch (error) {
    message.value = String(error)
  }
}
</script>
<template>
  <div
    class="overlay sc-backdrop"
    @pointerdown.self="$emit('close')"
    @keydown.esc.stop="$emit('close')"
  >
    <section v-dialog
      class="sc-dialog catalog"
      role="dialog"
      aria-modal="true"
      :aria-label="translate('Neumas')"
    >
      <header>
        <h2>{{ translate('Neumas') }}</h2>
        <select class="sc-select" :aria-label="translate('Tradição NABC')" v-model="font">
          <option v-for="(title, id) in traditions" :value="id" :key="id">
            {{ translate(title) }}
          </option>
        </select>
        <input
          class="sc-input"
          type="search"
          v-model="query"
          :placeholder="translate('Código ou nome')"
          autofocus
        />
        <button @click="$emit('close')" :aria-label="translate('Fechar')">×</button>
      </header>
      <main>
        <div class="list">
          <button
            v-for="c in results.slice(page * limit, (page + 1) * limit)"
            :key="c"
            @click="select(c)"
            :aria-pressed="code === c"
          >
            <NeumeDrawing :font="font" :code="c" /><strong>{{ c }}</strong>
            {{ describeNeume(font, c).name }}
            <small v-if="customNeumes.some((e) => e.code === c && e.font === font && e.hidden)">{{
              translate('Oculto')
            }}</small>
          </button>
        </div>
        <form @submit.prevent="save">
          <label
            >{{ translate('Neuma ou sequência NABC')
            }}<input
              class="sc-input"
              :value="code"
              @input="select(($event.target as HTMLInputElement).value)"
              maxlength="256"
              placeholder="vi/pe"
          /></label>
          <template v-if="valid">
            <NeumeDrawing :font="font" :code="code" />
            <strong>{{ info.name }}</strong>
            <span>{{ info.family }} · {{ translate(info.meaning) }}</span>
            <small>{{ translate(info.source) }}</small>
          </template>
          <span v-else>{{ translate('Código inválido nesta tradição') }}</span>
          <label>{{ translate('Nome próprio') }}<input class="sc-input" v-model="name" /></label>
          <label
            ><input type="checkbox" v-model="hidden" /> {{ translate('Ocultar nas buscas') }}</label
          >
          <button class="sc-btn sc-btn--filled" :disabled="!valid">
            {{ translate('Salvar') }}
          </button>
          <div role="status">{{ translate(message) }}</div>
        </form>
      </main>
      <footer>
        <button :disabled="page === 0" @click="page--">‹</button>
        {{ page + 1 }} / {{ Math.max(1, Math.ceil(results.length / limit)) }} · {{ results.length }}
        <button :disabled="(page + 1) * limit >= results.length" @click="page++">›</button>
        <button class="sc-btn" @click="transfer(false)">{{ translate('Importar nomes…') }}</button>
        <button class="sc-btn" @click="transfer(true)">{{ translate('Exportar nomes…') }}</button>
      </footer>
    </section>
  </div>
</template>
<style scoped>
.catalog {
  width: min(900px, 94vw);
  height: min(660px, 90vh);
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 20px;
}
header,
footer,
main,
.list button {
  display: flex;
  align-items: center;
  gap: 12px;
}
header h2,
footer button:nth-child(2) {
  margin-right: auto;
}
main {
  min-height: 0;
  flex: 1;
  align-items: stretch;
}
.list {
  flex: 1;
  overflow: auto;
}
.list button {
  width: 100%;
  padding: 6px;
  text-align: left;
  border-bottom: 1px solid var(--rule);
}
.list svg {
  flex: none;
}
.list button[aria-pressed='true'] {
  background: var(--rubric-wash);
}
form {
  width: 36%;
  display: flex;
  flex-direction: column;
  gap: 12px;
  overflow: auto;
  padding: 0 10px;
  overflow-wrap: anywhere;
}
input.sc-input {
  width: 100%;
}
</style>
