<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { X, Image, AlignLeft, Trash2 } from '@lucide/vue'
import { t } from './i18n'
import type { BookletBlock, BookletTool } from './booklet'
const props = defineProps<{
  blocks: BookletBlock[]; active: boolean; ready: boolean; isProject: boolean
  tool?: BookletTool; before?: number; selected?: number; hasGaps: boolean; missing: boolean; preparing: boolean
}>()
const emit = defineEmits<{
  close: []; tool: [tool:BookletTool]; select: [id:number]; addText:[text:string]
  addImage:[file:File]; update:[id:number,change:{text:string}|{percentage:number}]; remove:[id:number]; clear:[]
}>()
const chosen = computed(()=>props.blocks.find(b=>b.id===props.selected))
const content = ref('')
const percentage = ref(70)
watch(chosen, b=>{
  content.value=b?.kind==='text'?b.text:''
  percentage.value=b?.kind==='image'?b.percentage:70
},{immediate:true})
watch(()=>props.tool, (tool)=>{if(tool==='text'&&!chosen.value)content.value=''})
const fileInput=ref<HTMLInputElement>()
const canAdd=computed(()=>props.ready && props.active && props.before!==undefined)
function pickImage(){ if(canAdd.value)fileInput.value?.click() }
function imageChanged(event:Event){
  const input=event.target as HTMLInputElement
  const file=input.files?.[0]
  if(file&&canAdd.value)emit('addImage',file)
  input.value=''
}
defineExpose({pickImage})
</script>
<template>
  <aside class="sc-panel booklet-panel" :aria-label="t('Conteúdo entre pautas')">
    <div class="sc-panel__head">
      <strong>{{ t('Conteúdo entre pautas') }}</strong>
      <button class="sc-btn sc-btn--icon" :aria-label="t('Fechar')" @click="emit('close')"><X/></button>
    </div>
    <div class="booklet-fields">
      <p v-if="preparing" role="status">{{ t('Preparando imagem…') }}</p>
      <div class="sc-seg" role="group" :aria-label="t('Conteúdo entre pautas')">
        <button class="sc-btn" :aria-pressed="tool==='text'" :disabled="!ready||!active" @click="emit('tool','text')"><AlignLeft/>{{ t('Adicionar texto') }}</button>
        <button class="sc-btn" :aria-pressed="tool==='image'" :disabled="!ready||!active" @click="emit('tool','image')"><Image/>{{ t('Adicionar imagem') }}</button>
      </div>
      <p v-if="!isProject">{{ t('Ao inserir conteúdo, a partitura será transformada em um projeto .notker. O GABC original não será alterado.') }}</p>
      <template v-if="!active">
        <p>{{ t('A música mudou desde a composição. Remova os blocos antigos e escolha novamente os intervalos.') }}</p>
        <button class="sc-btn" :disabled="!ready" @click="emit('clear')">{{ t('Remover todos os blocos antigos') }}</button>
      </template>
      <template v-else>
        <p v-if="missing">{{ t('Um bloco não cabe entre as pautas atuais. Remova-o ou ajuste o papel ou a capitular.') }}</p>
        <p v-if="tool&&!hasGaps">{{ t('Não há intervalo disponível entre pautas. Insira uma quebra de linha ou ajuste a capitular.') }}</p>
        <p v-else-if="tool&&before===undefined">{{ t('Clique no intervalo destacado entre as pautas.') }}</p>
        <template v-if="tool==='text'&&before!==undefined">
          <label>{{ t('Texto livre') }}<textarea class="sc-textarea" data-booklet-editor-text v-model="content" rows="4" maxlength="20000" :disabled="!ready"/></label>
          <button class="sc-btn sc-btn--filled" data-booklet-editor-add :disabled="!canAdd||!content.trim()" @click="emit('addText',content.trim())">{{ t('Adicionar texto') }}</button>
        </template>
        <button v-if="tool==='image'&&before!==undefined" class="sc-btn" :disabled="!canAdd" @click="pickImage">{{ t('Adicionar imagem') }}</button>
        <input ref="fileInput" data-booklet-editor-file type="file" accept="image/*" hidden @change="imageChanged"/>
      </template>
      <div v-if="blocks.length" class="booklet-list">
        <button v-for="block in blocks" :key="block.id" class="sc-btn" :aria-pressed="selected===block.id" @click="emit('select',block.id)">
          <component :is="block.kind==='image'?Image:AlignLeft"/>
          <span>{{ block.kind==='text'?block.text:block.name }}</span>
        </button>
      </div>
      <template v-if="chosen&&active">
        <label v-if="chosen.kind==='text'">{{ t('Texto livre') }}<textarea class="sc-textarea" v-model="content" maxlength="20000" rows="4" :disabled="!ready"/></label>
        <label v-else>{{ t('Largura da imagem (%)') }}<input class="sc-input" data-booklet-editor-width type="number" min="10" max="100" v-model.number="percentage" :disabled="!ready"/></label>
        <button class="sc-btn" data-booklet-editor-update :disabled="!ready||(chosen.kind==='text'?!content.trim()||content===chosen.text:!Number.isFinite(percentage)||percentage<10||percentage>100||percentage===chosen.percentage)"
          @click="emit('update',chosen.id,chosen.kind==='text'?{text:content.trim()}:{percentage:Math.round(percentage)})">{{ t('Aplicar alterações') }}</button>
        <button class="sc-btn" data-booklet-editor-remove :disabled="!ready" @click="emit('remove',chosen.id)"><Trash2/>{{ t('Remover bloco') }}</button>
      </template>
    </div>
  </aside>
</template>
<style scoped>
.booklet-panel{width:245px;flex:none;overflow:auto}
.booklet-panel .sc-panel__head{display:flex;align-items:center;justify-content:space-between;gap:6px;padding:6px 8px}
.booklet-fields{display:flex;flex-direction:column;gap:9px;padding:10px}
.booklet-fields p,.booklet-fields label{font-size:13px;margin:0}
.booklet-fields label{display:grid;gap:4px}
.booklet-fields .sc-seg{display:flex;flex-wrap:wrap}
.booklet-fields .sc-seg button{flex:1}
.booklet-list{display:grid;gap:4px;border-top:1px solid var(--rule);padding-top:6px}
.booklet-list button{justify-content:flex-start;min-width:0}
.booklet-list span{overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
</style>
