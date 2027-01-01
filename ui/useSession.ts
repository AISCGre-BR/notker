import { onBeforeUnmount, ref, watch, type Ref } from 'vue'
import { invoke } from './timing'
import type { Score } from './model'
import { onTiming } from './timing'

// Registra o que a pessoa faz durante um teste: cliques, teclas, avisos,
// erros e o GABC resultante de cada mudança.
export function useSession(score: Ref<Score | undefined>, notice: Ref<string>) {
  const recording = ref(false)
  const cleanup: (() => void)[] = []
  let queue: Promise<unknown> = Promise.resolve()

  function log(type: string, data: Record<string, unknown> = {}) {
    if (!recording.value) return
    const line = JSON.stringify({ time: new Date().toISOString(), type, ...data })
    queue = queue.then(() => invoke('session_log', { line })).catch(() => {})
  }
  function describe(target: EventTarget | null) {
    if (!(target instanceof Element)) return ''
    const named = target.closest('button, [data-box], [title], input, textarea, select')
    if (!named) return target.tagName
    return (
      named.getAttribute('data-box') ||
      named.getAttribute('title') ||
      named.getAttribute('aria-label') ||
      named.textContent?.trim().slice(0, 60) ||
      named.tagName
    )
  }
  function listen(type: string, handler: (event: any) => void) {
    window.addEventListener(type, handler, true)
    cleanup.push(() => window.removeEventListener(type, handler, true))
  }
  async function snapshot() {
    try {
      const [text] = await invoke<[string, string]>('recovery_text')
      log('partitura', { text })
    } catch (error) {
      log('erro', { message: String(error) })
    }
  }
  async function start() {
    try {
      recording.value = (await invoke<boolean>('session_log', { line: null })) === true
    } catch {
      return
    }
    if (!recording.value) return
    log('inicio', { screen: [window.innerWidth, window.innerHeight] })
    onTiming((command, ms, screen) =>
      log('tempo', {
        command,
        ms: Math.round(ms * 10) / 10,
        screen: screen === undefined ? undefined : Math.round(screen * 10) / 10,
        groups: score.value?.groups.length,
      }),
    )
    cleanup.push(() => onTiming())
    let down: { x: number; y: number } | undefined
    listen('pointerdown', (e: PointerEvent) => {
      down = { x: e.clientX, y: e.clientY }
      log('clique', { button: e.button, ...down, target: describe(e.target) })
    })
    listen('pointerup', (e: PointerEvent) => {
      if (down && Math.hypot(e.clientX - down.x, e.clientY - down.y) > 3)
        log('arrasto', { from: down, x: e.clientX, y: e.clientY })
      down = undefined
    })
    listen('keydown', (e: KeyboardEvent) => {
      if (!['Shift', 'Control', 'Alt', 'Meta'].includes(e.key))
        log('tecla', { key: e.key, ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey })
    })
    listen('error', (e: ErrorEvent) => log('erro', { message: e.message }))
    listen('unhandledrejection', (e: PromiseRejectionEvent) =>
      log('erro', { message: String(e.reason) }),
    )
    if (score.value) void snapshot()
    cleanup.push(watch(score, () => void snapshot()))
    cleanup.push(watch(notice, (message) => message && log('aviso', { message })))
  }
  void start()
  onBeforeUnmount(() => cleanup.forEach((stop) => stop()))
  return recording
}
