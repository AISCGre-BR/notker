// Dados que formam o cabeçalho da partitura, usados na janela do título e no painel lateral.
export const headingFields = {
  name: ['Título', 'Ex.: Kyrie eleison'],
  'office-part': ['Parte litúrgica', 'Ex.: Introitus'],
  occasion: ['Ocasião', 'Ex.: Dominica Resurrectionis'],
  commentary: ['Referência', 'Ex.: Ps. 138, 18'],
} as const
export const modeField = { mode: ['Modo', 'De 1 a 8'] } as const
export const officeParts = [
  'Introitus', 'Graduale', 'Alleluia', 'Tractus', 'Sequentia', 'Offertorium', 'Communio',
  'Kyriale', 'Antiphona', 'Responsorium', 'Responsorium breve', 'Hymnus', 'Psalmus', 'Canticum',
  'Invitatorium', 'Toni communes', 'Varia',
]
export type HeaderChange = { name: string; value: string | null }
