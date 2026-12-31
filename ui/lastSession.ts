// Só guarda a referência ao arquivo salvo e a posição da interface. O conteúdo
// não fica aqui: revisões não salvas pertencem exclusivamente à recuperação.
export const sessionViews = ['score', 'split', 'code', 'inspect', 'text', 'modern'] as const
export type LastSession = {
  path: string
  piece: number
  selected: number
  anchor?: number
  view: typeof sessionViews[number]
  zoom: number
}
const key = 'notker.session.v1'
const index = (value: unknown) => typeof value === 'number' && Number.isSafeInteger(value) && value >= 0
export function readSession(): LastSession | undefined {
  try {
    const s = JSON.parse(localStorage.getItem(key) ?? 'null')
    if (s && typeof s.path === 'string' && s.path.length > 0 &&
        index(s.piece) && index(s.selected) &&
        (s.anchor === undefined || index(s.anchor)) &&
        sessionViews.includes(s.view) &&
        typeof s.zoom === 'number' && Number.isFinite(s.zoom) && s.zoom >= 30 && s.zoom <= 400)
      return s
  } catch {
    // Uma preferência ausente, inválida ou indisponível não impede a abertura.
  }
}
export function writeSession(session?: LastSession) {
  try {
    if (session) localStorage.setItem(key, JSON.stringify(session))
    else localStorage.removeItem(key)
  } catch {
    // Retomar a sessão é opcional; não impede editar ou salvar.
  }
}
