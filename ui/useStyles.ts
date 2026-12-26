// O estilo em uso vem da partitura, se ela tiver um, ou do estilo geral deste computador.
import { computed, onBeforeUnmount, ref, watch, type Ref } from 'vue'
import { engravingText, parseEngraving, readEngraving, type Engraving } from './engraving'
import { fontRoles, loadedFonts, textFonts } from './fonts'
import type { Score } from './model'
import { parseStyle, readPresets, styleHeader, styleText, type Preset } from './presets'
import { loadSystemFont } from './systemFonts'

type Change = { name: string; value: string | null }
async function resolve(source: Record<string, unknown>) {
  const names = fontRoles
    .map(([key]) => source[key])
    .filter((name): name is string => typeof name === 'string')
    .filter((name) => !textFonts.includes(name) && !loadedFonts.has(name))
  await Promise.allSettled([...new Set(names)].map(loadSystemFont))
  return parseEngraving(source)
}

export function useStyles(
  score: Ref<Score | undefined>,
  /** Muda quando outra peça passa a ser a atual. */
  identity: Ref<unknown>,
  editable: Ref<boolean>,
  setMetadata: (changes: Change[]) => Promise<boolean | undefined>,
  notify: (message: string) => void,
) {
  const general = ref(readEngraving())
  const presets = ref(readPresets())
  const engraving = ref<Engraving>({ ...general.value })
  const header = computed(
    () => score.value?.headers?.filter(([name]) => name === styleHeader).at(-1)?.[1],
  )
  const own = computed(() => header.value !== undefined)
  /** Há um ajuste que ainda não chegou ao cabeçalho da partitura. */
  const waiting = ref(false)
  let known = styleText(engraving.value)
  let timer: ReturnType<typeof setTimeout>

  function store(key: string, text: string) {
    try {
      localStorage.setItem(key, text)
    } catch {
      notify('Os ajustes de aparência serão mantidos só nesta sessão.')
    }
  }
  function show(style: Engraving) {
    known = styleText(style)
    engraving.value = { ...style }
  }
  // Um ajuste ainda não gravado pertence à peça anterior.
  watch(identity, forget)
  watch(
    [header, identity],
    async ([text]) => {
      if (waiting.value) return
      if (text === undefined) return show(general.value)
      const source = parseStyle(text) ?? {}
      const style = parseEngraving(source)
      if (styleText(style) !== styleText(engraving.value)) show(style)
      // As fontes do sistema chegam depois, sem segurar a abertura da peça.
      const complete = await resolve(source)
      if (header.value === text && !waiting.value && styleText(complete) !== styleText(style))
        show(complete)
    },
    { immediate: true },
  )
  watch(
    engraving,
    (style) => {
      const text = styleText(style)
      if (text === known) return
      known = text
      if (!own.value) {
        general.value = { ...style }
        return
      }
      waiting.value = true
      clearTimeout(timer)
      timer = setTimeout(flush, 400)
    },
    { deep: true },
  )
  watch(
    general,
    (style) => {
      store('notker.engraving', engravingText(style))
      if (!own.value && styleText(style) !== known) show(style)
    },
    { deep: true },
  )
  watch(presets, (list) => store('notker.presets', JSON.stringify(list)))
  watch(editable, (ready) => ready && waiting.value && void flush())
  onBeforeUnmount(() => clearTimeout(timer))

  // Uma gravação por vez. Uma segunda ocuparia o documento e o salvar seria ignorado.
  let writing: Promise<void> | undefined
  /** Grava o ajuste pendente no cabeçalho. Chame antes de salvar ou desfazer. */
  function flush() {
    clearTimeout(timer)
    writing ??= writePending().finally(() => (writing = undefined))
    return writing
  }
  async function writePending() {
    while (waiting.value && editable.value) {
      const text = styleText(engraving.value)
      const done = await setMetadata([{ name: styleHeader, value: text }])
      if (!done || styleText(engraving.value) === text) waiting.value = false
    }
  }
  function forget() {
    clearTimeout(timer)
    waiting.value = false
  }
  async function keepInScore(on: boolean) {
    forget()
    await setMetadata([{ name: styleHeader, value: on ? styleText(engraving.value) : null }])
  }
  async function choose(preset: Preset, target: 'current' | 'general' = 'current') {
    const style = await resolve(preset.style)
    if (target === 'general') general.value = style
    else engraving.value = style
  }
  function savePreset(name: string, style: Engraving) {
    const preset = { name: name.trim(), style: JSON.parse(styleText(style)) as Preset['style'] }
    const at = presets.value.findIndex((p) => p.name === name)
    presets.value =
      at < 0 ? [...presets.value, preset] : presets.value.map((p, i) => (i === at ? preset : p))
  }
  function renamePreset(old: string, name: string) {
    presets.value = presets.value.map((p) => (p.name === old ? { ...p, name: name.trim() } : p))
  }
  function removePreset(name: string) {
    presets.value = presets.value.filter((p) => p.name !== name)
  }
  return {
    engraving,
    general,
    presets,
    own,
    waiting,
    flush,
    forget,
    keepInScore,
    choose,
    savePreset,
    renamePreset,
    removePreset,
  }
}
