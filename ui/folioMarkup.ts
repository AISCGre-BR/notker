/** Diretivas de autoria do folheto. O HTML extraído continua sendo fonte
 * editorial não confiável. Somente o compositor isolado e validado poderá
 * renderizá-lo; este módulo nunca insere conteúdo no documento da interface. */
export type FolioInsert = {
  before: number
  html: string
}

export type FolioChant = {
  ref: string
  /** Assinatura estrutural booklet_basis da revisão Rust. */
  basis?: string
  inserts: FolioInsert[]
}

function contentNodes(parent: ParentNode) {
  return Array.from(parent.childNodes).filter(
    (node) => node.nodeType !== 8 && !(node.nodeType === 3 && !node.textContent?.trim()),
  )
}

function onlyAttributes(element: Element, allowed: readonly string[]) {
  if (Array.from(element.attributes).some((attr) => !allowed.includes(attr.name)))
    throw new Error('Atributo não reconhecido na diretiva do folheto.')
}

/** Lê a ocorrência já analisada por um parser HTML, preservando o conteúdo
 * das inserções. Não tenta interpretar CSS ou validar HTML arbitrário. */
export function readFolioChant(element: Element): FolioChant {
  if (element.localName !== 'notker-chant') throw new Error('Era esperada uma ocorrência de canto.')
  onlyAttributes(element, ['ref', 'basis'])
  const ref = element.getAttribute('ref')
  if (!ref || !/^[a-zA-Z0-9_-]+$/.test(ref)) throw new Error('Referência de canto inválida.')
  const basis = element.getAttribute('basis') ?? undefined
  if (basis !== undefined && !/^[0-9a-f]{16}$/.test(basis))
    throw new Error('Assinatura da estrutura musical inválida.')
  const inserts: FolioInsert[] = []
  for (const child of contentNodes(element)) {
    if (child.nodeType !== 1 || (child as Element).localName !== 'notker-insert')
      throw new Error('Dentro do canto, use somente inserções editoriais.')
    const insert = child as Element
    onlyAttributes(insert, ['before'])
    const position = insert.getAttribute('before')
    const before = Number(position)
    if (!position || !/^[1-9][0-9]*$/.test(position) || !Number.isSafeInteger(before))
      throw new Error('Fronteira musical inválida.')
    if (inserts.length && before < inserts.at(-1)!.before)
      throw new Error('As inserções devem seguir a ordem musical.')
    if (insert.querySelector('notker-chant, notker-insert'))
      throw new Error('Não é permitido aninhar diretivas dentro de uma inserção.')
    inserts.push({ before, html: insert.innerHTML })
  }
  if (inserts.length && !basis)
    throw new Error('As inserções precisam da assinatura da estrutura musical.')
  return { ref, basis, inserts }
}

/** Entrada de código para o protótipo. Um template é inerte, inclusive
 * quando a fonte contém imagens ou scripts. Nunca conecte esse template
 * ou seus nós ao DOM da aplicação. A validação editorial é outra etapa. */
export function parseFolioChant(source: string, doc: Document = document): FolioChant {
  const template = doc.createElement('template')
  template.innerHTML = source
  const nodes = contentNodes(template.content)
  if (nodes.length !== 1 || nodes[0].nodeType !== 1)
    throw new Error('Era esperada uma única ocorrência de canto.')
  return readFolioChant(nodes[0] as Element)
}
