// As fontes de exportação são recursos locais, mas não precisam ocupar o
// JavaScript inicial. Cada importação entrega a URI autocontida sob demanda.
// Usamos módulos (não fetch externo) também no protocolo interno do Tauri.
import { fontPath } from './fonts'
import { t } from './i18n'

const bundled = import.meta.glob<string>('./fonts/*.{otf,ttf}', {
  import: 'default',
  query: '?inline',
})
export const files: Record<string, string> = Object.create(null)
const pending = new Map<string, Promise<string>>()

export function dataPath(name: string) {
  return name === 'Junicode' ? './fonts/Junicode-Regular.otf' : fontPath(name)
}

/** Inclui recursos ainda não importados e as fontes do sistema já registradas. */
export function knownFont(name: string) {
  const path = fontPath(name)
  return Object.hasOwn(bundled, path) || Object.hasOwn(files, path)
}

export function fontData(name: string): Promise<string> {
  return loadData(fontPath(name), name)
}

// O Junicode do PDF é o fallback distribuído, não uma fonte do sistema
// com o mesmo nome. A exportação SVG continua usando o estilo escolhido.
export function pdfFontData(name: string): Promise<string> {
  return loadData(dataPath(name), name)
}

export function unavailableFont(name: string) {
  return new Error(t('Fonte de exportação indisponível:') + ' ' + name)
}

function loadData(path: string, name: string): Promise<string> {
  if (Object.hasOwn(files, path)) return Promise.resolve(files[path])
  const request = pending.get(path)
  if (request) return request
  const load = bundled[path]
  if (!load) return Promise.reject(unavailableFont(name))
  const loading = load()
    .then((data) => (files[path] = data))
    .finally(() => pending.delete(path))
  pending.set(path, loading)
  return loading
}
