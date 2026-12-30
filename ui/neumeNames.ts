import { reactive } from 'vue'
import { readUnit } from './nabcEdit'
import type { Tradition } from './nabc'

const names: Record<string,string> = {
  vi:'Virga', pu:'Punctum', ta:'Tractulus', un:'Uncinus', gr:'Gravis', pe:'Pes (podatus)',
  cl:'Clivis', po:'Porrectus', to:'Torculus', ci:'Climacus', sc:'Scandicus',
  pf:'Porrectus flexus', sf:'Scandicus flexus', tr:'Torculus resupinus', st:'Stropha',
  ds:'Distropha', ts:'Tristropha', bv:'Bivirga', tv:'Trivirga', pr:'Pressus maior',
  pi:'Pressus minor', or:'Oriscus', sa:'Scandicus', qi:'Quilisma (2 laços)',
  ql:'Quilisma', vs:'Virga strata', ni:'Nihil', oc:'Oriscus-clivis', pq:'Pes quassus',
  pt:'Pes stratus', tg:'Trigonus',
}
const meanings: Record<string,string> = {
  vi:'Uma nota',pu:'Uma nota',ta:'Uma nota',un:'Uma nota',pe:'Duas notas ascendentes',
  cl:'Duas notas descendentes',po:'Descida e subida',to:'Subida e descida',
  ci:'Três ou mais notas descendentes',sc:'Três ou mais notas ascendentes',
  pf:'Descida, subida e descida',sf:'Subida seguida de descida',tr:'Subida, descida e subida',
  ds:'Duas strophae',ts:'Três strophae',bv:'Duas virgae',tv:'Três virgae',
  ni:'Base vazia para sinais adicionais',
}
const letters: Record<string,string> = {
  lsal:'altius',lsam:'altius mediocriter',lsb:'bene',lsc:'celeriter',lscm:'celeriter mediocriter',
  lsco:'coniunguntur',lscw:'celeriter',lsd:'deprimatur',lse:'equaliter',lseq:'equaliter',
  lsew:'equaliter',lsfid:'fideliter',lsfr:'frendor',lsg:'gutture',lsi:'iusum',
  lsim:'iusum mediocriter',lsiv:'iusum valde',lsk:'klenche',lsl:'levare',lslb:'levare bene',
  lslc:'levare celeriter',lslen:'leniter',lslm:'levare mediocriter',lslp:'levare parvum',
  lslt:'levare tenere',lsm:'mediocriter',lsmoll:'molliter',lsp:'parvum',lspar:'paratim',
  lspfec:'perfecte',lspm:'parvum mediocriter',lspulcre:'pulcre',lss:'sursum',
  lssb:'sursum bene',lssc:'sursum celeriter',lssimil:'similiter',lssimul:'simul',
  lssm:'sursum mediocriter',lsst:'sursum tenere',lssta:'statim',lst:'tenere',
  lstb:'tenere bene',lstm:'tenere mediocriter',lstw:'tenere',lsv:'valde',lsvol:'volubiliter',
  lsx:'expectare',lsa:'augete',lsnl:'non levare',lsnt:'non tenere','lseq-': 'equaliter',
}
Object.assign(letters, { lsequ:'equaliter',lsmd:'mediocriter',lsf:'fastigium',lsh:'humiliter',
  lssimp:'simpliciter',lssimpl:'simpliciter',lshn:'humiliter nectum',lssp:'sursum parum',
  lshp:'humiliter parum',lsn:'non (tenere), negare, nectum, naturaliter',lsth:'tenere humiliter',
  lti:'iusum',ltdo:'deorsum',ltdr:'devertit',ltdx:'devexum',ltps:'prode sub eam',
  ltqm:'quam mox',ltsb:'sub',ltsj:'subjice',ltsl:'saltim',ltsn:'sonare',ltsp:'supra',
  ltsr:'sursum',ltst:'saltate',ltus:'ut supra' })

// As correspondências explicitamente documentadas na tabela de Cardine reproduzida
// pelo GregorioNabcRef, pp. 12–15 de Gregorian Semiology. Não atribua variantes
// deduzidas apenas pelo código à tabela.
const cardine: Record<Tradition,Record<string,string>> = { gregall:{}, grelaon:{} }
function row(font:Tradition,name:string,codes:string) {
  for (const code of codes.split(' ')) cardine[font][code] = name
}
row('gregall','Climacus','ci ci1 cilsc3 cilst2 ci- ciS ciS1 visut1su2 ciG ciG1 ciM ci> ci~')
row('gregall','Torculus','to tolsc3 tolsc4lst3 tolst2 to- to-1 toS toS1 toS2 toS3 toG toM toM1 to>')
row('gregall','Clivis','cl cllsc3 cllst2 cl-lst2 cl- clS- clS clS1 clM cl> cl>1 cl~')
row('gregall','Pes subbipunctis','pesu2 vippt1su2lsc3 pe-su2 pe-1su2 peSsu2 peSsut2 vippt1su2 vi-!ci pesu1suw1 pesu1sux1 pe-1sut2 toS2sut1')
row('gregall','Porrectus flexus','pf pflsc2 pf1lsc2 pflst2 pf- pfS sfM pfM pf> pf~')
row('grelaon','Climacus','ci pusu1sun1 visu2 unsun2 visu2lst3 cl>1')
row('grelaon','Torculus','to toS1 toG toGlsa5 toSlsa5 toSsun1lsa5 tolst9 to>')
row('grelaon','Pes subbipunctis','tosu1 tosun1 vippn1su2 unppn1sun2 tosu1lsc5 tosun1lsa5 visu1sun1')
row('grelaon','Clivis','cl clG cllsn9 cllst9 clGlsa5 clG1 clM cl>')
row('grelaon','Porrectus','po poG poM po>')
row('grelaon','Pes','pe peG pelsn3 pelst2 pelsc2 pe>1')
export type NeumeEntry = { font: Tradition; code: string; name: string; hidden: boolean }
export function validateEntries(value:unknown): NeumeEntry[] {
  if (!Array.isArray(value)) throw Error('Catálogo inválido')
  const seen = new Set<string>()
  return value.map(item => {
    if (!item || !['gregall','grelaon'].includes(item.font) ||
      typeof item.code !== 'string' || !item.code || !/^[a-zA-Z0-9!+~<>\- /\x60]+$/.test(item.code) ||
      typeof item.name !== 'string' || typeof item.hidden !== 'boolean') throw Error('Entrada inválida')
    const key = item.font+':'+item.code
    if (seen.has(key)) throw Error('Código duplicado')
    seen.add(key)
    return {font:item.font,code:item.code,name:item.name,hidden:item.hidden}
  })
}
function stored() {
  try { return validateEntries(JSON.parse(localStorage.getItem('notker.neumeNames') ?? '[]')) } catch { return [] }
}
export const customNeumes = reactive<NeumeEntry[]>(stored())
export function setNeumes(entries: NeumeEntry[]) {
  const checked = validateEntries(entries)
  localStorage.setItem('notker.neumeNames',JSON.stringify(checked))
  customNeumes.splice(0,customNeumes.length,...checked)
}
export function hiddenNeume(font:Tradition,code:string) {
  return customNeumes.some(e=>e.font===font && e.code===code && e.hidden)
}
export function describeNeume(font:Tradition,code:string) {
  const parts:string[] = [], signs:string[] = []
  for (let i=0;i<code.length;) {
    if (/[ /\x60]/.test(code[i])) { i++; continue }
    const unit=readUnit(code,i)
    for(const base of unit.key.split('!')) if (base) parts.push(names[base.slice(0,2)] ?? base)
    for(const {code:addition} of unit.additions) {
      if (addition.startsWith('l')) signs.push(letters[addition.slice(0,-1)] ?? addition)
      else signs.push(addition)
    }
    i=unit.end
  }
  const custom=customNeumes.find(e=>e.font===font&&e.code===code)?.name
  const exact=cardine[font][code]
  const family=names[code.slice(0,2)]
  return { name:custom || exact || parts.join(' + ') || code,
    family: family ?? '—', meaning: meanings[code.slice(0,2)] ?? '',
    parts, signs, source:custom?'Nome próprio':exact?'Cardine · Gregorian Semiology, tabela reproduzida em GregorioNabcRef':'GregorioNabcRef · descrição NABC' }
}
const normalize=(s:string)=>s.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().replace(/[^a-z0-9]/g,'')
export function matchesNeume(font:Tradition,code:string,query:string) {
  if (!query.trim()) return true
  const q=normalize(query), d=describeNeume(font,code)
  if (!q) return code.includes(query)
  return [code,d.name,d.family,...d.parts].some(s=> {
    const v=normalize(s)
    if(v.includes(q)) return true
    // Uma letra incorreta, omitida ou excedente em nomes com pelo menos 4 caracteres.
    if(q.length<4 || Math.abs(v.length-q.length)>1) return false
    let i=0,j=0,errors=0
    while(i<v.length && j<q.length) {
      if(v[i]===q[j]) { i++;j++;continue }
      if(++errors>1) return false
      if(v.length>=q.length)i++
      if(q.length>=v.length)j++
    }
    return errors+(v.length-i)+(q.length-j)<=1
  })
}
