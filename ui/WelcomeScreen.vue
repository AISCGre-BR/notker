<script setup lang="ts">
import {language,t as translate} from './i18n'
import { BookImage, Compass, FolderOpen, FolderPlus, Plus, Search } from '@lucide/vue'
import { ScoreIcon } from './scoreIcons'
import NoticeToast from './NoticeToast.vue'
import type { Recent } from './useDocument'

defineProps<{
  recent: Recent[]
  busy: boolean
  notice: string
  error: boolean
  /** Primeira vez: convida para o tour. */
  invite: boolean
}>()
const emit = defineEmits<{
  create: []
  project: []
  open: []
  search: []
  reference: []
  example: []
  recent: [path: string]
  dismiss: []
  report: []
  tour: []
  skipTour: []
}>()
</script>

<template>
  <div class="welcome">
    <select v-model="language" :aria-label="translate('Idioma')" class="sc-select languages">
      <option value="pt-BR">Português (Brasil)</option>
      <option value="en">English</option>
      <option value="it">Italiano</option>
    </select>
    <div class="center">
      <h1><span class="notker-logo" role="img" aria-label="Notker"></span></h1>
      <section v-if="invite" class="sc-panel invite" aria-label="Tour">
        <Compass />
        <p>
          <strong>{{ translate('Bem-vindo! É a sua primeira vez aqui?') }}</strong>
          {{ translate('Conheça a janela em doze passos, com uma partitura de exemplo.') }}
        </p>
        <button class="sc-btn" @click="emit('skipTour')">{{ translate('Agora não') }}</button>
        <button class="sc-btn sc-btn--filled" :disabled="busy" @click="emit('tour')">
          {{ translate('Fazer o tour') }}
        </button>
      </section>
      <div class="cards">
        <button class="card primary" :disabled="busy" @click="emit('create')">
          <Plus />{{ translate('Nova partitura') }}
        </button>
        <button class="card" :disabled="busy" @click="emit('project')">
          <FolderPlus />{{ translate('Novo projeto') }}
        </button>
        <button class="card" :title="translate('Abrir GABC, PDF ou imagem')" :disabled="busy" @click="emit('open')">
          <FolderOpen />{{ translate('Abrir…') }}
        </button>
        <button class="card" :disabled="busy" @click="emit('search')">
          <Search />{{ translate('Buscar no GregoBase') }}
        </button>
        <button
          class="card"
          :title="translate('Recuperar o GABC ou reconhecer a partitura com o original ao lado')"
          :disabled="busy"
          @click="emit('reference')"
        >
          <BookImage />{{ translate('Copiar de um PDF ou imagem') }}
          <small>OMR · Beta</small>
        </button>
        <button class="card" :disabled="busy" @click="emit('example')">
          <ScoreIcon />{{ translate('Partitura de exemplo') }}
        </button>
      </div>
      <section v-if="recent.length" class="sc-panel recent" aria-labelledby="recent-title">
        <div class="sc-panel__head">
          <h2 id="recent-title" class="sc-panel__title">{{ translate('Últimos arquivos abertos') }}</h2>
        </div>
        <ul class="sc-list">
          <li v-for="file in recent" :key="file.path">
            <button
              class="sc-list__row"
              :title="file.path"
              :disabled="busy"
              @click="emit('recent', file.path)"
            >
              <span class="sc-list__name">{{ file.name }}</span>
              <span class="sc-list__date">{{ file.folder }}</span>
            </button>
          </li>
        </ul>
      </section>
    </div>
    <NoticeToast
      v-if="notice"
      :message="notice"
      :error="error"
      @close="emit('dismiss')"
      @report="emit('report')"
    />
  </div>
</template>

<style scoped>
.languages {position:absolute;top:16px;right:16px}
.welcome {
  position: relative;
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
  overflow: auto;
}
/* Margens automáticas centralizam sem cortar o topo em janelas baixas. */
.center {
  display: grid;
  justify-items: center;
  gap: 32px;
  width: min(900px, 100%);
  margin: auto;
  padding: 32px 24px;
}
h1 {
  margin: 0;
}
.notker-logo {
  width: min(320px, 70vw);
}
.invite {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 12px 16px;
}
.invite p {
  flex: 1;
  margin: 0;
}
.invite strong {
  display: block;
}
.invite .lucide {
  flex: none;
  color: var(--rubric);
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 20px;
  width: 100%;
}
.card {
  flex-direction: column;
  gap: 14px;
  min-height: 150px;
  padding: 16px;
  border-radius: var(--radius-lg);
  background: var(--piece);
  box-shadow: var(--piece-shadow);
  font-size: 15px;
  font-weight: 500;
}
.card .lucide {
  width: 24px;
  height: 24px;
}
.primary {
  box-shadow:
    var(--highlight),
    var(--elev-1),
    0 0 0 2px var(--rubric);
}
.primary .lucide {
  color: var(--rubric);
}
.recent {
  width: 100%;
}
.sc-list__row {
  width: 100%;
  border: 0;
  background: transparent;
  color: inherit;
  text-align: left;
}
.sc-list__name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
