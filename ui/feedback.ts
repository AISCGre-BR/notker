// Relatos de erro e sugestões. Nada sai do computador sem a pessoa revisar e enviar.
import { ref } from 'vue'

/** Destino dos relatos. Vazio, a janela oferece só a cópia do texto. */
export const feedbackEmail: string = 'giovanni.delchiaro@aiscgre.org.br'

export const feedbackKinds = { problem: 'Problema', suggestion: 'Sugestão' } as const
export type FeedbackKind = keyof typeof feedbackKinds
/** Fechar a janela por engano não apaga o que foi escrito. */
export const feedbackDraft = ref('')

export type Report = {
  kind: FeedbackKind
  text: string
  /** Versão, sistema e último erro. */
  details?: string
  gabc?: string
  /** Arquivo .notker inteiro. */
  project?: string
}
/** As imagens do projeto não cabem num e-mail e podem ser pessoais. */
export const withoutImages = (project: string) =>
  project.replace(/data:image\/[\w.+-]+;base64,[A-Za-z0-9+/=]+/g, 'data:(imagem omitida)')

export function reportText({ text, details, gabc, project }: Report) {
  return [
    text.trim(),
    details && '--- Dados técnicos ---\n' + details,
    gabc && '--- GABC ---\n' + gabc.trim(),
    project && '--- Projeto ---\n' + withoutImages(project).trim(),
  ]
    .filter(Boolean)
    .join('\n\n')
}
// O Windows recusa endereços com mais de cerca de 2.000 caracteres.
const urlLimit = 1900
/** Um relato longo demais para o endereço vai pela área de transferência. */
export function mailLink(address: string, kind: FeedbackKind, body: string) {
  const link = (text: string) =>
    'mailto:' +
    address +
    '?subject=' +
    encodeURIComponent('Notker: ' + feedbackKinds[kind].toLowerCase()) +
    '&body=' +
    encodeURIComponent(text.replace(/\r?\n/g, '\r\n'))
  const url = link(body)
  return url.length <= urlLimit
    ? { url, paste: false }
    : { url: link('Cole aqui o relato, que já foi copiado (Ctrl+V).'), paste: true }
}
