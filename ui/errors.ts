// Últimos erros, para o relato de problemas. Só a operação, a hora e a
// mensagem; o texto das partituras não entra. Fica neste computador.
export type ErrorEntry = { time: string; source: string; message: string; detail?: string }

const key = 'notker.errors'
const limit = 10
/** A pasta pessoal leva o nome de quem usa o computador. */
export const redact = (text: string) =>
  text.replace(/(\/home\/|\/Users\/|[A-Za-z]:\\Users\\)[^/\\\s"']+/g, '~')

function load(): ErrorEntry[] {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? '[]')
    return Array.isArray(saved) ? saved : []
  } catch {
    return []
  }
}
let entries = load()

export function recordError(source: string, error: unknown) {
  const message = redact(String(error)).slice(0, 500)
  const stack = error instanceof Error ? error.stack : undefined
  const detail = stack && redact(stack.split('\n').slice(0, 6).join('\n'))
  const last = entries.at(-1)
  if (last?.source === source && last.message === message) entries.pop()
  entries = [...entries, { time: new Date().toISOString(), source, message, detail }].slice(-limit)
  try {
    localStorage.setItem(key, JSON.stringify(entries))
  } catch {
    /* sem espaço ou sessão privada */
  }
}

export const errorReport = () =>
  entries
    .map((e) => `${e.time} [${e.source}] ${e.message}${e.detail ? '\n' + e.detail : ''}`)
    .join('\n')

// Nas operações com arquivo, o motivo costuma vir do sistema e não diz o que falhou.
const actions: Record<string, string> = {
  save_score: 'Salvar',
  export_score: 'Exportar',
  export_latex: 'Exportar',
  export_collection: 'Exportar',
  export_gabc_compatible: 'Exportar',
  open_file: 'Abrir',
  open_recent: 'Abrir',
  incoming_file: 'Abrir',
}
/** A operação cuja falha produziu esta mensagem, se for uma com arquivo. */
export function failedAction(message: string) {
  const last = entries.at(-1)
  return last && last.message === redact(message).slice(0, 500) ? actions[last.source] : undefined
}
