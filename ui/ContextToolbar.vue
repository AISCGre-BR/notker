<script setup lang="ts">
import { computed } from 'vue'
import { ChevronDown, ChevronUp } from '@lucide/vue'
import ToolbarScroll from './ToolbarScroll.vue'
import { t } from './i18n'
import { runAction } from './actions'
import type { InterfaceProfile } from './preferences'
import type { ResolvedTab, ToolbarTabId, ResolvedAction } from './toolbar'

const props = defineProps<{
  tabs: ResolvedTab[]
  active: ToolbarTabId
  collapsed: boolean
  profile: InterfaceProfile
  project: boolean
}>()
const emit = defineEmits<{ tab: [id: ToolbarTabId]; collapse: [value: boolean] }>()
const selected = computed(() => props.tabs.find(tab => tab.id === props.active))
const tooltip = (item: ResolvedAction) => [
  item.action.label, item.action.shortcut && '(' + item.action.shortcut + ')',
  item.action.disabled && (item.action.disabledReason || t('Indisponível agora')),
].filter(Boolean).join(' · ')
// Comandos que só fazem sentido com um projeto aberto, e o que o cria a partir da peça.
const projectOnly = new Set(['file.saveAsGabc', 'project.printAll'])
function visible(item: ResolvedAction) {
  return props.project ? item.id !== 'project.convert' : !projectOnly.has(item.id)
}
</script>
<template>
  <section class="context-toolbar" :class="profile" :aria-label="t('Barras de ferramentas')" data-tour="toolbar">
    <div class="toolbar-tabs">
      <ToolbarScroll class="categories" :label="t('Categorias de ferramentas')"
        :previous="t('Categorias anteriores')" :next="t('Mais categorias')">
        <button v-for="tab in tabs" :key="tab.id" type="button" :data-toolbar-tab="tab.id"
          :aria-pressed="active === tab.id" class="category" @click="emit('tab', tab.id)">
          {{ t(tab.label) }}
        </button>
      </ToolbarScroll>
      <button class="sc-btn sc-btn--icon collapse" type="button" :aria-expanded="!collapsed"
        :title="t(collapsed ? 'Expandir ferramentas' : 'Recolher ferramentas')"
        :aria-label="t(collapsed ? 'Expandir ferramentas' : 'Recolher ferramentas')" @click="emit('collapse', !collapsed)">
        <component :is="collapsed ? ChevronDown : ChevronUp" />
      </button>
    </div>
    <div v-if="!collapsed && selected" class="toolbar-row" :aria-label="t(selected.label)">
      <ToolbarScroll :key="active" class="toolbar-groups" :label="t('Comandos da categoria')"
        :previous="t('Ferramentas anteriores')" :next="t('Mais ferramentas')">
        <section v-for="group in selected.groups.filter(g => g.items.some(visible))" :key="group.label" class="toolbar-group"
          role="group" :aria-label="t(group.label)">
          <div class="toolbar-items">
            <span v-for="item in group.items.filter(visible)" :key="item.id" class="action-wrap" :title="tooltip(item)">
              <button type="button" class="toolbar-action" :data-action-id="item.id"
                :title="tooltip(item)" :aria-label="item.short ? t(item.short) : item.action.label"
                :aria-description="item.action.disabled ? item.action.disabledReason || t('Indisponível agora') : undefined"
                :aria-pressed="item.action.checked" :disabled="item.action.disabled" @click="runAction(item.action)">
                <component :is="item.icon" />
                <span class="action-label">{{ item.short ? t(item.short) : item.action.label }}</span>
              </button>
            </span>
          </div>
          <span class="group-label" aria-hidden="true">{{ t(group.label) }}</span>
        </section>
      </ToolbarScroll>
    </div>
  </section>
</template>
<style scoped>
.context-toolbar { background: var(--parchment); border-bottom: 1px solid var(--rule-soft); min-width: 0; }
.toolbar-tabs { display: flex; align-items: center; gap: 3px; padding: 0 8px; min-width: 0; }

.category { flex: none; padding: 5px 12px; border-radius: 4px 4px 0 0; font-size: 13px; box-shadow: none; background: none; color: var(--ink-soft); border-bottom: 2px solid transparent; }
.category[aria-pressed="true"] { color: var(--ink); font-weight: 650; border-bottom-color: var(--rubric); background: var(--rubric-wash); }
.collapse { flex: none; }
.toolbar-row { display: flex; align-items: center; padding: 4px 5px; gap: 3px; min-width: 0; }
.toolbar-groups { --toolbar-gap: 8px; }
.toolbar-group { display: flex; flex: none; flex-direction: column; gap: 2px; }
.toolbar-group:not(:last-child) { border-right: 1px solid var(--rule); padding-right: var(--toolbar-gap); }
.toolbar-items { display: flex; align-items: stretch; gap: 3px; flex: 1; }
.action-wrap { display: flex; }
.toolbar-action { gap: 3px; flex-direction: column; justify-content: center; padding: 4px 6px; min-width: 44px; min-height: 46px; max-width: 100px; background: transparent; box-shadow: none; font-size: 12px; line-height: 1.15; }
.toolbar-action svg { width: 20px; height: 20px; flex: none; }
.toolbar-action[aria-pressed="true"] {
  background: var(--rubric-wash);
  color: var(--rubric);
  box-shadow: inset 0 0 0 1px currentColor;
}
.toolbar-action[data-action-id="notation.insert"][aria-pressed="true"] {
  background: var(--verdigris-wash);
  color: var(--verdigris);
}
.action-label { text-align: center; text-wrap: balance; }
.action-wrap:has(:disabled) { cursor: not-allowed; }
.toolbar-action:disabled { pointer-events: none; }
.category:focus-visible, .toolbar-action:focus-visible { outline: 2px solid var(--rubric); outline-offset: -2px; }
.advanced .action-label { display: none; }
.advanced .toolbar-action { min-width: 34px; min-height: 34px; padding: 4px; }
.group-label { font-size: 12px; font-weight: 600; color: var(--ink-muted); text-align: center; }
@media (max-width: 1000px) {
  .category { padding-inline: 9px; }
  .toolbar-groups { --toolbar-gap: 5px; }
  .beginner .toolbar-action { padding-inline: 4px; }
}
</style>
