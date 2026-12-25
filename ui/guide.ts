// O tutorial e o manual do repositório são os mesmos textos exibidos no app.
import { Marked } from 'marked'

/** O mesmo identificador que o GitHub gera para os títulos. */
export const slug = (text: string) =>
  text
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .trim()
    .replace(/\s/g, '-')

/** Trechos entre estas marcas só interessam a quem lê no repositório. */
export const userText = (source: string) =>
  source.replace(/<!-- só no repositório -->[^]*?<!-- fim -->\n?/g, '')

/** Só links internos funcionam no app; os demais viram texto. */
export function renderGuide(source: string, images: Record<string, string>) {
  const marked = new Marked({
    renderer: {
      heading({ tokens, depth, text }) {
        return `<h${depth} id="${slug(text)}">${this.parser.parseInline(tokens)}</h${depth}>`
      },
      link({ href, tokens }) {
        const text = this.parser.parseInline(tokens)
        return /^(#|(tutorial|manual)\.md)/.test(href) ? `<a href="${href}">${text}</a>` : text
      },
      image({ href, text }) {
        return images[href] ? `<img src="${images[href]}" alt="${text}">` : ''
      },
    },
  })
  return marked.parse(userText(source), { async: false })
}
