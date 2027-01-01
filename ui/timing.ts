import { invoke as call, type InvokeArgs } from '@tauri-apps/api/core'
import { recordError } from './errors'

// Toda chamada ao Rust passa aqui: erros para o relato e, numa sessão
// registrada (NOTKER_SESSAO), os tempos.
type Report = (command: string, ms: number, screen?: number) => void
let report: Report | undefined
export const onTiming = (next?: Report) => (report = next)

// Falhas esperadas, como estar sem rede, não ocupam o registro de erros.
const quiet = new Set(['session_log', 'check_updates'])

async function send<T>(command: string, args?: InvokeArgs): Promise<T> {
  try {
    return await (args === undefined ? call<T>(command) : call<T>(command, args))
  } catch (error) {
    if (!quiet.has(command)) recordError(command, error)
    throw error
  }
}

export async function invoke<T>(command: string, args?: InvokeArgs): Promise<T> {
  const listener = report
  // Medir o próprio registro geraria outro registro, sem fim.
  if (!listener || command === 'session_log') return send<T>(command, args)
  const start = performance.now()
  const result = await send<T>(command, args)
  const answered = performance.now()
  // Dois quadros: o redesenho da resposta já foi para a tela.
  requestAnimationFrame(() =>
    requestAnimationFrame(() => listener(command, answered - start, performance.now() - answered)),
  )
  return result
}
