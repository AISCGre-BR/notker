<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Circle, PenLine, Type, X, Trash2 } from '@lucide/vue'
import { t } from './i18n'
import { maestroColors, type MaestroDraft, type MaestroMark, type MaestroTool } from './maestro'
const props = defineProps<{ marks:MaestroMark[]; ready:boolean; selected:number }>()
const tool = defineModel<MaestroTool | undefined>('tool')
const color = defineModel<string>('color',{required:true})
const text = defineModel<string>('text',{required:true})
const visible = defineModel<boolean>('visible',{required:true})
const output = defineModel<boolean>('output',{required:true})
const emit = defineEmits<{close:[];circles:[];select:[index:number];update:[index:number,mark:MaestroDraft];remove:[index:number]}>()
const current = ref<number>()
const chosen = computed(()=>current.value===undefined?undefined:props.marks[current.value])
watch(()=>props.marks,()=>{if(current.value!==undefined && !props.marks[current.value]) current.value=undefined})
function choose(i:number) {
  current.value=i
  tool.value=undefined
  const mark=props.marks[i]
  color.value=mark.draft.color
  if (mark.draft.shape.type==='text') text.value=mark.draft.shape.text
  if (mark.active) emit('select',mark.draft.note)
}
function update(reanchor=false) {
  if (current.value===undefined || !chosen.value) return
  const d=chosen.value.draft
  const shape=d.shape.type==='text'?{...d.shape,text:text.value.trim()}:d.shape
  if (shape.type==='text'&&!shape.text) return
  emit('update',current.value,{...d,note:reanchor?props.selected:d.note,color:color.value,shape})
}
const tools = [{id:'circle',label:'Circular nota',icon:Circle},{id:'text',label:'Escrever texto',icon:Type},{id:'draw',label:'Desenhar',icon:PenLine}] as const
const labels={circle:'Círculo',text:'Texto',draw:'Desenho'} as const
</script>
<template>
  <aside class="sc-panel maestro-panel" :aria-label="t('Marcações do maestro')">
    <div class="sc-panel__head">
      <strong>{{ t('Marcações do maestro') }}</strong>
      <button class="sc-btn sc-btn--icon" :aria-label="t('Fechar')" @click="emit('close')"><X/></button>
    </div>
    <div class="maestro-fields">
      <p>{{ t('O GABC incorporado aos arquivos exportados também guarda as marcações, mesmo quando elas não são impressas.') }}</p>
        <div class="sc-seg maestro-tools" role="group" :aria-label="t('Marcações do maestro')">
          <button v-for="item in tools" :key="item.id" :title="t(item.label)" :aria-label="t(item.label)" :aria-pressed="tool===item.id"
            :disabled="!ready" @click="tool=tool===item.id?undefined:item.id;current=undefined"><component :is="item.icon"/></button>
        </div>
        <p class="muted">{{ t(tool==='draw'?'Arraste para desenhar perto das notas.':tool==='text'?'Escreva abaixo e clique na pauta.':tool==='circle'?'Clique nas notas que deseja circular.':'Escolha uma ferramenta ou selecione uma marcação.') }}</p>
        <div class="maestro-colors" role="group" :aria-label="t('Cor')">
          <button v-for="c in maestroColors" :key="c" class="maestro-swatch" :style="{background:c}" :aria-label="c" :aria-pressed="color===c" @click="color=c"/>
          <input type="color" v-model="color" :aria-label="t('Cor')" />
        </div>
        <label v-if="tool==='text'||chosen?.draft.shape.type==='text'" class="maestro-text">
          {{ t('Texto') }}
          <input class="sc-input" v-model="text" maxlength="240" :placeholder="t('Lembrete do maestro')" />
        </label>
        <button class="sc-btn" :disabled="!ready" @click="emit('circles')">{{ t('Circular seleção') }}</button>
        <label class="maestro-toggle"><input type="checkbox" v-model="visible"/>{{ t('Mostrar marcações') }}</label>
        <label class="maestro-toggle"><input type="checkbox" v-model="output"/>{{ t('Incluir marcações na impressão e exportação') }}</label>
        <div v-if="marks.length" class="maestro-list">
          <div v-for="(mark,i) in marks" :key="i" class="maestro-row">
            <button class="sc-btn" :aria-pressed="current===i" @click="choose(i)">
              <i :style="{background:mark.draft.color}"></i>
              <span>{{ mark.draft.shape.type==='text'?mark.draft.shape.text:t(labels[mark.draft.shape.type]) }} · {{ mark.draft.note+1 }}</span>
              <small v-if="!mark.active"> {{ t('Revisar posição') }}</small>
            </button>
            <button class="sc-btn sc-btn--icon" :aria-label="t('Excluir marcação')" :disabled="!ready" @click="emit('remove',i);current=undefined"><Trash2/></button>
          </div>
        </div>
        <template v-if="chosen">
          <button class="sc-btn" :disabled="!ready||!chosen.active" @click="update()">{{ t('Aplicar alterações') }}</button>
          <button class="sc-btn" :disabled="!ready||selected<0" @click="update(true)">{{ t('Mover para a nota selecionada') }}</button>
        </template>
    </div>
  </aside>
</template>
<style scoped>
.maestro-panel { width: 245px; flex: none; overflow: auto; }
.maestro-panel .sc-panel__head { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 6px 8px; }
.maestro-fields { padding: 10px; display: flex; flex-direction: column; gap: 9px; }
.maestro-fields p { margin: 0; font-size: 13px; }
.maestro-tools button { flex: 1; }
.maestro-colors { display: flex; gap: 5px; align-items:center; flex-wrap: wrap; }
.maestro-swatch { width: 22px; height: 22px; border: 2px solid transparent; border-radius: 50%; cursor:pointer; }
.maestro-swatch[aria-pressed="true"] { outline: 2px solid var(--ink); outline-offset: 2px; }
.maestro-colors input { width: 28px; height: 24px; padding: 0; }
.maestro-text { display:grid; gap: 4px; font-size: 13px; }
.maestro-toggle { display:flex; align-items:flex-start; gap: 6px; font-size:13px; }
.maestro-toggle input { flex:none; }
.maestro-list { display:grid; gap:3px; border-top:1px solid var(--rule); padding-top:6px; }
.maestro-row { display:flex; gap:3px; align-items:center; }
.maestro-row > button:first-child { flex:1; min-width:0; justify-content:flex-start; }
.maestro-row span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
.maestro-row i { width:10px;height:10px;border-radius:50%;flex:none; }
.maestro-row small { color:var(--danger); }
</style>
