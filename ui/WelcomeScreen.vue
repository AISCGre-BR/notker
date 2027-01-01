<script setup lang="ts">
import { t } from './i18n'
import { BookImage, BookOpen, Compass, FileMusic, FileText, FolderOpen, FolderPlus, Plus, Search, Settings, ChevronRight } from '@lucide/vue'
import { ScoreIcon } from './scoreIcons'
import NoticeToast from './NoticeToast.vue'
import type { Recent } from './useDocument'
import type { MenuAction } from './actions'

const props = defineProps<{
  recent: Recent[]
  displayName: string
  busy: boolean
  notice: string
  error: boolean
  invite: boolean
  actions: ReadonlyMap<string, MenuAction>
}>()
const emit = defineEmits<{
  action: [id: string]
  dismiss: []
  report: []
  skipTour: []
}>()
const choices = [
  { id: 'file.open', icon: FolderOpen, label: 'Abrir…', description: 'GABC, projeto, PDF ou imagem' },
  { id: 'project.new', icon: FolderPlus, label: 'Novo projeto', description: 'Reúna várias partituras em um arquivo.' },
  { id: 'file.gregobase', icon: Search, label: 'Buscar no GregoBase', description: 'Encontre um canto pelo nome.' },
  { id: 'file.importMedia', icon: BookImage, label: 'Copiar de um PDF ou imagem', description: 'Reconhecimento de partitura · Beta' },
  { id: 'help.example', icon: ScoreIcon, label: 'Partitura de exemplo', description: 'Experimente a edição com uma peça pronta.' },
] as const
function fileIcon(name: string) {
  const extension = name.split('.').pop()?.toLowerCase()
  if (extension === 'notker') return FolderOpen
  if (extension === 'pdf') return FileText
  if (['png', 'jpg', 'jpeg', 'webp', 'svg', 'bmp', 'tif', 'tiff', 'gif'].includes(extension ?? '')) return BookImage
  return FileMusic
}
const disabled = (id: string) => props.busy || !props.actions.has(id) || !!props.actions.get(id)?.disabled
</script>

<template>
  <div class="welcome">
    <div class="center">
      <header class="welcome-head">
        <div>
          <h1><span class="notker-logo" role="img" aria-label="Notker"></span></h1>
          <p>{{ t('Editor de canto gregoriano') }}</p>
        </div>
        <button class="sc-btn sc-btn--elevated" data-action-id="settings.general" :disabled="disabled('settings.general')" @click="emit('action', 'settings.general')">
          <Settings />{{ t('Configurações') }}
        </button>
      </header>
      <div class="welcome-content">
        <section class="start" aria-labelledby="welcome-start">
          <h2 id="welcome-start" class="welcome-greeting">{{ displayName.trim() ? t('Olá, {name}!').replace('{name}', () => displayName.trim()) : t('Começar') }}</h2>
          <button class="card primary" data-action-id="file.new" :disabled="disabled('file.new')" @click="emit('action', 'file.new')">
            <span class="primary-icon"><Plus /></span>
            <span class="card-copy"><strong>{{ t('Nova partitura') }}</strong><small>{{ t('Comece do zero, busque um canto ou use uma referência.') }}</small></span>
            <ChevronRight class="arrow" />
          </button>
          <div class="cards">
            <button v-for="choice in choices" :key="choice.id" class="card" :data-action-id="choice.id"
              :disabled="disabled(choice.id)" @click="emit('action', choice.id)">
              <component :is="choice.icon" />
              <span class="card-copy"><strong>{{ t(choice.label) }}</strong><small>{{ t(choice.description) }}</small></span>
            </button>
          </div>
        </section>
        <section class="recent" aria-labelledby="recent-title">
          <h2 id="recent-title">{{ t('Últimos arquivos abertos') }}</h2>
          <ul v-if="recent.length" class="recent-list">
            <li v-for="file in recent.slice(0, 6)" :key="file.path">
              <button class="recent-file" :data-action-id="'recent:' + file.path" :title="file.path" :disabled="disabled('recent:' + file.path)"
                @click="emit('action', 'recent:' + file.path)">
                <span class="file-icon"><component :is="fileIcon(file.name)" /></span>
                <span class="file-info"><span class="file-name">{{ file.name }}</span><small v-if="file.folder">{{ file.folder }}</small></span>
                <ChevronRight class="arrow" />
              </button>
            </li>
          </ul>
          <div v-else class="empty-recent">
            <FolderOpen />
            <p>{{ t('Nenhum arquivo recente.') }}</p>
            <small>{{ t('As partituras que você abrir aparecerão aqui.') }}</small>
          </div>
        </section>
      </div>
      <section class="learning" aria-labelledby="welcome-learning">
        <div class="learning-copy">
          <Compass />
          <div><h2 id="welcome-learning">{{ t('Aprenda a usar o Notker') }}</h2>
            <p>{{ t('Conheça a janela em doze passos, com uma partitura de exemplo.') }}</p></div>
        </div>
        <div class="learning-actions">
          <button v-if="invite" class="sc-btn" @click="emit('skipTour')">{{ t('Agora não') }}</button>
          <button class="sc-btn" data-action-id="help.tutorial" :disabled="disabled('help.tutorial')" @click="emit('action', 'help.tutorial')"><BookOpen />{{ t('Tutorial') }}</button>
          <button class="sc-btn" data-action-id="help.manual" :disabled="disabled('help.manual')" @click="emit('action', 'help.manual')">{{ t('Manual') }}</button>
          <button :class="['sc-btn', invite ? 'sc-btn--filled' : 'sc-btn--elevated']" data-action-id="help.tour" :disabled="disabled('help.tour')" @click="emit('action', 'help.tour')">{{ t('Fazer o tour') }}</button>
        </div>
      </section>
    </div>
    <NoticeToast v-if="notice" :message="notice" :error="error" @close="emit('dismiss')" @report="emit('report')" />
  </div>
</template>

<style scoped>
.welcome { flex: 1; min-width: 0; overflow: auto; }
.center { display: grid; gap: 24px; width: min(1060px, 100%); margin: 0 auto; padding: 30px 28px; }
.welcome-head { display: flex; justify-content: space-between; align-items: start; gap: 16px; }
h1, h2, p { margin: 0; }
.notker-logo { width: min(220px, 52vw); }
.welcome-head p { color: var(--ink-muted); margin-top: 6px; }
.welcome-content { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr); gap: 28px; }
.start, .recent { min-width: 0; }
h2 { font-size: 15px; font-weight: 600; margin-bottom: 10px; color: var(--ink-soft); }
.cards { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-top: 10px; }
.card { width: 100%; justify-content: flex-start; text-align: left; gap: 12px; min-height: 74px; padding: 12px; border-radius: var(--radius-md); background: var(--piece); box-shadow: var(--piece-shadow); }
.card > .lucide, .card > svg { width: 21px; height: 21px; color: var(--rubric); flex: none; }
.card-copy { display: grid; gap: 3px; min-width: 0; }
.card-copy strong { font-size: 15px; font-weight: 600; line-height: 1.2; }
.card-copy small, .file-info small { color: var(--ink-muted); font-size: 12px; line-height: 1.25; overflow-wrap: anywhere; }
.primary { min-height: 88px; padding: 14px; background: var(--rubric-wash); box-shadow: 0 0 0 1px var(--rubric), var(--elev-1); }
.primary .card-copy strong { font-size: 18px; }
.primary-icon { padding: 13px; border-radius: var(--radius-md); background: var(--rubric); color: var(--surface-high); display: grid; place-items: center; }
.primary-icon .lucide { width: 24px; height: 24px; }
.arrow { margin-left: auto; flex: none; color: var(--ink-muted); }
/* Uma linha de três colunas: não herda a grelha de duas colunas nem
   a aparência nativa do botão de sc-list__row. */
.recent-list { list-style: none; margin: 0; padding: 5px 8px; background: var(--surface-high); border: 1px solid var(--rule-soft); border-radius: var(--radius-md); box-shadow: var(--elev-1); }
.recent-list li + li { border-top: 1px solid var(--rule-soft); }
.recent-file { box-sizing: border-box; display: grid; grid-template-columns: 34px minmax(0, 1fr) 16px; align-items: center; gap: 11px; width: 100%; min-height: 62px; padding: 9px 6px; text-align: left; background: transparent; color: var(--ink); border: 0; appearance: none; border-radius: var(--radius-sm); }
.recent-file:hover:not(:disabled) { background: var(--ink-wash); }
.recent-file::after { display: none; }
.recent-file:focus-visible { outline: 2px solid var(--rubric); outline-offset: -2px; }
.file-icon { width: 34px; height: 34px; display: grid; place-items: center; border-radius: var(--radius-sm); background: var(--rubric-wash); color: var(--rubric); }
.file-icon svg { width: 18px; height: 18px; }
.file-info { display: grid; gap: 3px; min-width: 0; }
.file-name { font-size: 14px; font-weight: 600; line-height: 1.25; }
.file-name, .file-info small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.recent-file .arrow { width: 16px; height: 16px; justify-self: end; }
.welcome-greeting { overflow-wrap: anywhere; }
.empty-recent { display: grid; justify-items: center; text-align: center; gap: 8px; border: 1px solid var(--rule-soft); border-radius: var(--radius-md); padding: 28px 16px; color: var(--ink-muted); }
.empty-recent .lucide { width: 30px; height: 30px; }
.learning { border-top: 1px solid var(--rule-soft); padding: 16px 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px; }
.learning-copy { display: flex; align-items: center; gap: 10px; }
.learning-copy > .lucide { color: var(--rubric); width: 24px; height: 24px; }
.learning h2 { margin: 0; }
.learning p { color: var(--ink-muted); font-size: 13px; }
.learning-actions { display: flex; flex-wrap: wrap; gap: 8px; }
@media (max-width: 740px) { .welcome-content { grid-template-columns: 1fr; gap: 22px; } .center { padding: 20px; } }
@media (max-width: 420px) { .cards { grid-template-columns: 1fr; } .welcome-head { flex-wrap: wrap; } }
</style>
