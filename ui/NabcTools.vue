<script setup lang="ts">
import {computed,ref,watch} from 'vue'
import {Search,ChevronLeft,ChevronRight} from '@lucide/vue'
import {character, nabcCatalog, palette, traditions, tradition, insertionPlacement, type Tradition, type NabcTool} from './nabc'
import type {Engraving} from './engraving'
import type {Score} from './model'
import {insertionAt, selectionAddress, type NabcInsertion} from './nabcInsertion'
const props=defineProps<{
  score: Score
  engraving: Engraving
  tool?: NabcTool
  group: number
  selected: number
  disabled:boolean
}>()
const emit=defineEmits<{choose:[tool?:NabcTool]; insert:[op:NabcInsertion,index:number]}>()
const names:Record<string,string>={
  vi:'Virga',pu:'Punctum',ta:'Tractulus',un:'Uncinus',gr:'Gravis',pe:'Pes',cl:'Clivis',
  po:'Porrectus',to:'Torculus',ci:'Climacus',sc:'Scandicus',pf:'Porrectus flexus',
  sf:'Scandicus flexus',tr:'Torculus resupinus',st:'Stropha',ds:'Distropha',ts:'Tristropha',
  bv:'Bivirga',tv:'Trivirga',pr:'Pressus maior',or:'Oriscus',sa:'Scandicus (sa)',
  qi:'Quilisma (2)',ql:'Quilisma',vs:'Virga strata',ni:'Nihil',oc:'Oriscus-clivis',
  pi:'Pressus minor',pq:'Pes quassus',pt:'Pes stratus',tg:'Trigonus'
}
const font=ref<Tradition>(props.tool?.font??tradition(props.score,props.engraving,0))
const split=ref(props.tool?.split??false)
const search=ref('')
const variants=ref(false)
const page=ref(0)
const limit=18
const query=computed(()=>search.value.trim())
const results=computed(()=>{
  const all=nabcCatalog(font.value).neumes
  if(!query.value) return variants.value?all:palette.filter(c=>character(font.value,c))
  const q=query.value
  return all.filter(code=>code.includes(q)||names[code.slice(0,2)]?.toLowerCase().includes(q.toLowerCase()))
    .sort((a,b)=>Number(b===q)-Number(a===q)||a.length-b.length)
})
const codes=computed(()=>variants.value||query.value? results.value.slice(page.value*limit,(page.value+1)*limit):results.value)
const selection=computed(()=>selectionAddress(props.score,props.group,props.selected))
const show=computed(()=>insertionPlacement(props.score,props.engraving,font.value))
const canSplit=computed(()=>(props.score.nabcLines??0)<=2)
watch(canSplit,ok=>{if(!ok)split.value=false})
watch([font,search,variants],()=>{page.value=0})
watch(split,()=>{if(props.tool)emit('choose',{...props.tool,split:split.value})})
function switchFont(next:Tradition){
  if(font.value===next)return
  emit('choose')
  font.value=next
  search.value=''
}
function choose(code:string){
  emit('choose',props.tool?.code===code?undefined:{font:font.value,code,split:split.value})
}
function insert(){
  if(props.tool && selection.value)emit('insert',insertionAt(props.score,props.engraving,props.tool,selection.value),props.selected)
}
</script>

<template>
  <div class="nabc-tools">
    <div class="options">
      <div class="sc-seg" role="group" aria-label="Tradição NABC">
        <button v-for="(label,key) in traditions" :key="key" :aria-pressed="key===font" @click="switchFont(key)">{{label}}</button>
      </div>
      <small v-if="show.hidden">Camada oculta em Aparência. Visível durante a inserção.</small>
      <small v-else>{{ tradition(score,engraving,0)===font?'1º':'2º' }} campo · {{ show.placement.above===font?'acima da pauta':'abaixo da letra' }}</small>
      <label class="search"><Search/><input class="sc-input" v-model="search" type="search" aria-label="Buscar neuma NABC" placeholder="Nome ou código NABC" spellcheck="false"/></label>
      <div class="sc-seg" v-if="!query">
        <button :aria-pressed="!variants" @click="variants=false">Básicos</button>
        <button :aria-pressed="variants" @click="variants=true">Variantes</button>
      </div>
      <div v-if="variants||query" class="pages">
        <button class="sc-btn sc-btn--icon" :disabled="!page" aria-label="Página anterior de neumas" @click="page--"><ChevronLeft/></button>
        <small aria-live="polite">{{results.length ? (page*limit+1)+'–'+Math.min(results.length,(page+1)*limit)+' de '+results.length : 'Nenhum neuma'}}</small>
        <button class="sc-btn sc-btn--icon" :disabled="(page+1)*limit>=results.length" aria-label="Próxima página de neumas" @click="page++"><ChevronRight/></button>
      </div>
    </div>
    <div class="scroll">
      <div class="tiles">
        <button v-for="code in codes" :key="code" :disabled="disabled" :aria-pressed="tool?.code===code"
          :title="names[code.slice(0,2)]+' · '+code" :aria-label="'Inserir NABC '+code+' · '+names[code.slice(0,2)]" @click="choose(code)">
          <span :style="{fontFamily:font}">{{character(font,code)}}</span>
          <span>{{code.length===2?names[code]:code}}</span>
        </button>
      </div>
    </div>
    <div class="options bottom">
      <label v-if="canSplit" class="check" title="Se necessário, divide o segmento antes da nota. Os sinais anteriores ficam no primeiro trecho."><input type="checkbox" v-model="split" /> Iniciar na nota clicada</label>
      <small v-if="!score.groups.some(g=>g.segments?.length && (g.lyric || g.nabc || g.symbols.some(s=>s.kind==='note')))">Insira uma nota ou sílaba para receber o neuma.</small>
      <small v-else-if="!tool">Escolha um neuma e clique na pauta para acrescentá-lo ao segmento.</small>
      <template v-else>
        <small aria-live="polite">{{tool.code}} · {{split?'Começa na nota escolhida.':'Acrescenta ao segmento.'}} Esc para sair.</small>
        <button class="sc-btn sc-btn--elevated" :disabled="disabled||!selection" @click="insert">Inserir na seleção</button>
      </template>
    </div>
  </div>
</template>
<style scoped>
.nabc-tools {min-height:0;display:flex;flex-direction:column;font-size:13px}
.options {display:grid;gap:8px;padding:4px 10px 10px}
.sc-seg > button {flex:1;justify-content:center;padding:0 6px}
.pages {display:flex;align-items:center;justify-content:space-between;gap:4px}
.search {position:relative}
.search svg {position:absolute;left:9px;top:7px;color:var(--ink-muted);pointer-events:none}
.search .sc-input {width:100%;height:30px;padding:0 8px 0 32px;font-size:13px}
.check {display:flex;align-items:center;gap:6px}
small {font-size:12px;color:var(--ink-muted);line-height:16px;overflow-wrap:anywhere}
.tiles {display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;padding:2px 12px 12px}
.tiles button {flex-direction:column;min-width:0;gap:2px;min-height:65px;padding:4px 2px;color:var(--ink-soft);background:var(--piece);box-shadow:var(--piece-shadow);font-size:11px;line-height:14px;overflow-wrap:anywhere}
.tiles button span:first-child {font-size:21px;line-height:31px;color:var(--ink)}
.tiles button[aria-pressed=true] {color:var(--rubric-soft);background:var(--rubric-wash);box-shadow:0 0 0 1.5px var(--rubric)}
.tiles button[aria-pressed=true] span:first-child {color:inherit}
.bottom {border-top:1px solid var(--rule-soft);padding-top:10px}
</style>
