<script setup lang="ts">
import { BookOpen, FolderOpen, Plus, Search } from '@lucide/vue'
import NoticeToast from './NoticeToast.vue'
import type { Recent } from './useDocument'

defineProps<{ recent: Recent[]; busy: boolean; notice: string; error: boolean }>()
const emit = defineEmits<{
  create: []
  open: []
  search: []
  example: []
  recent: [path: string]
  dismiss: []
  report: []
}>()
</script>

<template>
  <div class="welcome">
    <div class="center">
      <h1>Notker</h1>
      <div class="cards">
        <button class="card primary" :disabled="busy" @click="emit('create')">
          <Plus />Nova partitura
        </button>
        <button class="card" :disabled="busy" @click="emit('open')"><FolderOpen />Abrir…</button>
        <button class="card" :disabled="busy" @click="emit('search')">
          <Search />Buscar no GregoBase
        </button>
        <button class="card" :disabled="busy" @click="emit('example')">
          <BookOpen />Partitura de exemplo
        </button>
      </div>
      <section v-if="recent.length" class="sc-panel recent" aria-labelledby="recent-title">
        <div class="sc-panel__head">
          <h2 id="recent-title" class="sc-panel__title">Recentes</h2>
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
  font: 600 42px/48px var(--font-serif);
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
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
