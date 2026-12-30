import { reactive } from 'vue'
import { nameNeume } from './neumeLegacy/naming'
import catalog from './neumeLegacy/catalog.json'
import { readUnit } from './nabcEdit'
import { nabcCatalog, shapeNabc, type Tradition } from './nabc'

const names: Record<string, string> = {
  vi: 'Virga',
  pu: 'Punctum',
  ta: 'Tractulus',
  un: 'Uncinus',
  gr: 'Gravis',
  pe: 'Pes (podatus)',
  cl: 'Clivis',
  po: 'Porrectus',
  to: 'Torculus',
  ci: 'Climacus',
  sc: 'Scandicus',
  pf: 'Porrectus flexus',
  sf: 'Scandicus flexus',
  tr: 'Torculus resupinus',
  st: 'Stropha',
  ds: 'Distropha',
  ts: 'Tristropha',
  bv: 'Bivirga',
  tv: 'Trivirga',
  pr: 'Pressus maior',
  pi: 'Pressus minor',
  or: 'Oriscus',
  sa: 'Scandicus',
  qi: 'Quilisma (2 laços)',
  ql: 'Quilisma',
  vs: 'Virga strata',
  ni: 'Nihil',
  oc: 'Oriscus-clivis',
  pq: 'Pes quassus',
  pt: 'Pes stratus',
  tg: 'Trigonus',
}
const meanings: Record<string, string> = {
  vi: 'Uma nota',
  pu: 'Uma nota',
  ta: 'Uma nota',
  un: 'Uma nota',
  pe: 'Duas notas ascendentes',
  cl: 'Duas notas descendentes',
  po: 'Descida e subida',
  to: 'Subida e descida',
  ci: 'Três ou mais notas descendentes',
  sc: 'Três ou mais notas ascendentes',
  pf: 'Descida, subida e descida',
  sf: 'Subida seguida de descida',
  tr: 'Subida, descida e subida',
  ds: 'Duas strophae',
  ts: 'Três strophae',
  bv: 'Duas virgae',
  tv: 'Três virgae',
  ni: 'Base vazia para sinais adicionais',
}
const letters: Record<string, string> = {
  lsal: 'altius',
  lsam: 'altius mediocriter',
  lsb: 'bene',
  lsc: 'celeriter',
  lscm: 'celeriter mediocriter',
  lsco: 'coniunguntur',
  lscw: 'celeriter',
  lsd: 'deprimatur',
  lse: 'equaliter',
  lseq: 'equaliter',
  lsew: 'equaliter',
  lsfid: 'fideliter',
  lsfr: 'frendor',
  lsg: 'gutture',
  lsi: 'iusum',
  lsim: 'iusum mediocriter',
  lsiv: 'iusum valde',
  lsk: 'klenche',
  lsl: 'levare',
  lslb: 'levare bene',
  lslc: 'levare celeriter',
  lslen: 'leniter',
  lslm: 'levare mediocriter',
  lslp: 'levare parvum',
  lslt: 'levare tenere',
  lsm: 'mediocriter',
  lsmoll: 'molliter',
  lsp: 'parvum',
  lspar: 'paratim',
  lspfec: 'perfecte',
  lspm: 'parvum mediocriter',
  lspulcre: 'pulcre',
  lss: 'sursum',
  lssb: 'sursum bene',
  lssc: 'sursum celeriter',
  lssimil: 'similiter',
  lssimul: 'simul',
  lssm: 'sursum mediocriter',
  lsst: 'sursum tenere',
  lssta: 'statim',
  lst: 'tenere',
  lstb: 'tenere bene',
  lstm: 'tenere mediocriter',
  lstw: 'tenere',
  lsv: 'valde',
  lsvol: 'volubiliter',
  lsx: 'expectare',
  lsa: 'augete',
  lsnl: 'non levare',
  lsnt: 'non tenere',
  'lseq-': 'equaliter',
}
Object.assign(letters, {
  lsequ: 'equaliter',
  lsmd: 'mediocriter',
  lsf: 'fastigium',
  lsh: 'humiliter',
  lssimp: 'simpliciter',
  lssimpl: 'simpliciter',
  lshn: 'humiliter nectum',
  lssp: 'sursum parum',
  lshp: 'humiliter parum',
  lsn: 'non (tenere), negare, nectum, naturaliter',
  lsth: 'tenere humiliter',
  lti: 'iusum',
  ltdo: 'deorsum',
  ltdr: 'devertit',
  ltdx: 'devexum',
  ltps: 'prode sub eam',
  ltqm: 'quam mox',
  ltsb: 'sub',
  ltsj: 'subjice',
  ltsl: 'saltim',
  ltsn: 'sonare',
  ltsp: 'supra',
  ltsr: 'sursum',
  ltst: 'saltate',
  ltus: 'ut supra',
})

const legacyFamily = (font: Tradition) => (font === 'gregall' ? 'stgall' : 'laon')
const indexed = new Map(catalog.map((e) => [e.family + ':' + e.nabc, e]))
export function legacyCodes(font: Tradition) {
  return catalog.filter((e) => e.family === legacyFamily(font)).map((e) => e.nabc)
}
export function isDrawable(font: Tradition, code: string) {
  const drawing = shapeNabc(code, font, 20)
  return drawing.signs.length > 0 && !drawing.unsupported.length
}
const available = new Map<Tradition, string[]>()
export function neumeCodes(font: Tradition) {
  if (!available.has(font)) {
    const codes = new Set([...nabcCatalog(font).neumes, ...legacyCodes(font)])
    available.set(
      font,
      [...codes].filter((code) => isDrawable(font, code)),
    )
  }
  return [
    ...new Set([
      ...available.get(font)!,
      ...customNeumes.filter((e) => e.font === font).map((e) => e.code),
    ]),
  ]
}
export type NeumeEntry = { font: Tradition; code: string; name: string; hidden: boolean }
export function validateEntries(value: unknown): NeumeEntry[] {
  if (
    value &&
    typeof value === 'object' &&
    'kind' in value &&
    value.kind === 'notker-neume-overlay'
  ) {
    const overlay = value as unknown as {
      schema: number
      entries: Record<string, { names?: string[]; hidden?: boolean }>
      sequences?: Record<
        string,
        { family: string; nabc: string; names?: string[]; hidden?: boolean }
      >
    }
    if (![1, 2].includes(overlay.schema)) throw Error('Versão de catálogo incompatível')
    const converted = new Map<string, NeumeEntry>()
    for (const [id, item] of Object.entries(overlay.entries ?? {})) {
      const e = catalog.find((e) => e.id === id)
      if (e) {
        const font = e.family === 'stgall' ? 'gregall' : 'grelaon'
        converted.set(font + ':' + e.nabc, {
          font,
          code: e.nabc,
          name: item.names?.join(' · ') ?? '',
          hidden: !!item.hidden,
        })
      }
    }
    for (const item of Object.values(overlay.sequences ?? {})) {
      const font = item.family === 'stgall' ? 'gregall' : 'grelaon'
      converted.set(font + ':' + item.nabc, {
        font,
        code: item.nabc,
        name: item.names?.join(' · ') ?? '',
        hidden: !!item.hidden,
      })
    }
    value = [...converted.values()]
  }
  if (!Array.isArray(value)) throw Error('Catálogo inválido')
  const seen = new Set<string>()
  return value.map((item) => {
    if (
      !item ||
      !['gregall', 'grelaon'].includes(item.font) ||
      typeof item.code !== 'string' ||
      !item.code ||
      typeof item.name !== 'string' ||
      typeof item.hidden !== 'boolean'
    )
      throw Error('Entrada inválida')
    const key = item.font + ':' + item.code
    if (seen.has(key)) throw Error('Código duplicado')
    seen.add(key)
    if (
      !/^[a-zA-Z0-9!+~<>\- /\x60]+$/.test(item.code) ||
      !item.code.trim() ||
      item.code.length > 256 ||
      !isDrawable(item.font, item.code)
    )
      throw Error('Código NABC inválido: ' + item.code)
    return { font: item.font, code: item.code, name: item.name, hidden: item.hidden }
  })
}
function stored() {
  try {
    return validateEntries(JSON.parse(localStorage.getItem('notker.neumeNames') ?? '[]'))
  } catch {
    return []
  }
}
export const customNeumes = reactive<NeumeEntry[]>(stored())
export function setNeumes(entries: NeumeEntry[]) {
  const checked = validateEntries(entries)
  localStorage.setItem('notker.neumeNames', JSON.stringify(checked))
  searchIndex.clear()
  customNeumes.splice(0, customNeumes.length, ...checked)
}
export function hiddenNeume(font: Tradition, code: string) {
  return customNeumes.some((e) => e.font === font && e.code === code && e.hidden)
}
function metadata(font: Tradition, code: string) {
  const parts: string[] = [],
    signs: string[] = []
  for (let i = 0; i < code.length;) {
    if (/[ /\x60]/.test(code[i])) {
      i++
      continue
    }
    const unit = readUnit(code, i)
    for (const base of unit.key.split('!')) if (base) parts.push(names[base.slice(0, 2)] ?? base)
    for (const { code: addition } of unit.additions) {
      if (addition.startsWith('l')) signs.push(letters[addition.slice(0, -1)] ?? addition)
      else signs.push(addition)
    }
    i = unit.end
  }
  const naming = nameNeume(code, legacyFamily(font))
  const entry = indexed.get(legacyFamily(font) + ':' + code)
  const exact = naming.canonical[0]?.name || entry?.name
  const family = names[code.slice(0, 2)]
  return {
    name: exact || (parts.length > 1 ? parts.join(' + ') : naming.displayNames[0]) || code,
    family: family ?? parts[0] ?? naming.displayNames[0] ?? '—',
    meaning: entry?.meaning || meanings[code.slice(0, 2)] || naming.systematic || '',
    parts,
    signs,
    terms: [...naming.terms, ...(entry?.terms ?? [])],
    source:
      [
        ...new Set(
          [...naming.provenance, ...(entry?.provenance ?? [])].map((p) => p.source + ' · ' + p.via),
        ),
      ].join('; ') || 'Nome sistemático · GregorioNabcRef',
  }
}
// A nomenclatura do catálogo é estável mesmo quando os nomes próprios mudam.
const descriptions = new Map<string, ReturnType<typeof metadata>>()
export function describeNeume(font: Tradition, code: string) {
  const id = font + ':' + code
  let info = descriptions.get(id)
  if (!info) {
    info = metadata(font, code)
    if (indexed.has(legacyFamily(font) + ':' + code)) descriptions.set(id, info)
  }
  const name = customNeumes.find((e) => e.font === font && e.code === code)?.name
  return name ? { ...info, name, source: 'Nome próprio' } : info
}
const searchIndex = new Map<string, string[]>()
function normalizedTerms(font: Tradition, code: string) {
  const key = font + ':' + code
  if (!searchIndex.has(key)) {
    const d = describeNeume(font, code)
    searchIndex.set(
      key,
      [code, d.name, d.family, ...d.name.split(' · '), ...d.parts, ...d.terms].map(normalize),
    )
  }
  return searchIndex.get(key)!
}
const normalize = (s: string) =>
  s
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replace(/[^a-z0-9]/g, '')
export function matchesNeume(font: Tradition, code: string, query: string) {
  if (!query.trim()) return true
  const q = normalize(query)
  if (!q) return code.includes(query)
  return normalizedTerms(font, code).some((v) => {
    if (v.includes(q)) return true
    // Uma letra incorreta, omitida ou excedente em nomes com pelo menos 4 caracteres.
    if (q.length < 4 || Math.abs(v.length - q.length) > 1) return false
    let i = 0,
      j = 0,
      errors = 0
    while (i < v.length && j < q.length) {
      if (v[i] === q[j]) {
        i++
        j++
        continue
      }
      if (++errors > 1) return false
      if (v.length >= q.length) i++
      if (q.length >= v.length) j++
    }
    return errors + (v.length - i) + (q.length - j) <= 1
  })
}
