import { computed, onBeforeUnmount, ref, shallowRef, watch, type Ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Score } from './model'
import type { SourceGroup } from './gabcPositions'

// Só pedimos a grafia ao Rust nas vistas em que ela está visível.
// Enquanto há um rascunho, nenhuma operação na pauta pode substituí-lo.
export function useGabc(
  visible: Ref<boolean>,
  piece: Ref<number>,
  score: Ref<Score | undefined>,
  busy: Ref<boolean>,
  publish: (piece: number, text: string) => Promise<SourceGroup[]>,
) {
  const text = ref('')
  const base = ref('')
  const groups = shallowRef<SourceGroup[]>([])
  const error = ref('')
  const ready = ref(false)
  const converted = ref(false)
  const applying = ref(false)
  const pending = computed(() => text.value !== base.value)
  let accepted: Score | undefined
  let timer: ReturnType<typeof setTimeout>
  let newline = '\n'
  let wait = 400

  function reset() {
    clearTimeout(timer)
    text.value = base.value
    error.value = ''
  }
  watch([visible, score], async ([active, page], _, cleanup) => {
    if (active && page && page === accepted) {
      accepted = undefined
      return
    }
    accepted = undefined
    ready.value = false
    error.value = ''
    if (!active || !page) return
    let stale = false
    cleanup(() => {
      stale = true
    })
    try {
      const [source, gly, locations] = await invoke<[string, boolean, SourceGroup[]]>(
        'gabc_source',
        { piece: piece.value },
      )
      if (stale) return
      newline = source.includes('\r\n') ? '\r\n' : '\n'
      text.value = base.value = source.replace(/\r\n?/g, '\n')
      groups.value = locations
      converted.value = gly
      ready.value = true
    } catch (e) {
      if (!stale) {
        text.value = base.value = ''
        error.value = String(e)
      }
    }
  })

  async function apply() {
    clearTimeout(timer)
    if (!pending.value || !ready.value || applying.value) return
    if (busy.value) return schedule()
    const submitted = text.value
    applying.value = busy.value = true
    try {
      groups.value = await publish(piece.value, submitted.replaceAll('\n', newline))
      base.value = submitted
      error.value = ''
    } catch (e) {
      if (submitted === text.value) error.value = String(e)
    } finally {
      busy.value = applying.value = false
      if (pending.value && text.value !== submitted) schedule()
    }
  }
  function schedule() {
    clearTimeout(timer)
    if (pending.value) timer = setTimeout(apply, wait)
  }
  function input(value: string, delay = 400) {
    wait = delay
    text.value = value
    error.value = ''
    schedule()
  }
  function accept(page: Score) {
    accepted = page
  }
  onBeforeUnmount(() => clearTimeout(timer))
  return { text, groups, pending, ready, error, converted, applying, input, apply, reset, accept }
}
