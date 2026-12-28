// Alturas de referência do resumo GABC. O editor transpõe o desenho a
// partir da nota escolhida e conserva a letra e os campos NABC do segmento.
export const patterns = [
  ['fgh', 'Três ascendentes'],
  ['f!gh', 'Punctum e pes juntos'],
  ['fg!hv', 'Pes e virga juntos'],
  ['f/gh', 'Punctum e pes separados'],
  ['f//gh', 'Separação dupla'],
  ['ge', 'Clivis'],
  ['gi', 'Pes'],
  ['geg', 'Porrectus'],
  ['gi_g_', 'Torculus com episemas'],
  ['gege', 'Porrectus flexus'],
  ['ge~', 'Clivis deminuta'],
  ["gvF'E~", 'Climacus com ictus'],
  ['gwig>.', 'Torculus com quilisma'],
  ['geg~', 'Porrectus deminutus'],
  ['fgOh', 'Salicus'],
  ['ggOf', 'Oriscus entre notas'],
  ['gqh', 'Pes quadratus'],
  ['gwh', 'Quilisma pes'],
  ['gWh', 'Quilisma pes quadratus'],
] as const

export const attachments = [
  ['..', 'Mora dupla'],
  ['r', 'Cavum'],
  ['r0', 'Linea cava'],
  ['r1', 'Acento'],
  ['r2', 'Acento inv.'],
  ['r3', 'Círculo'],
  ['r4', 'Semicírculo'],
  ['r5', 'Semic. inv.'],
] as const

/** O ataque vale para a primeira nota do neuma; as terminações, para a última. */
export const liquescences = [
  ['~', 'Deminutus'],
  ['<', 'Auctus ↑'],
  ['>', 'Auctus ↓'],
  ['-', 'Initio debilis'],
] as const

export const pitchedSigns = { flat: 'x', natural: 'y', sharp: '#', manualCustos: '+' } as const
export const pitchedLabels = {
  flat: 'Bemol',
  natural: 'Bequadro',
  sharp: 'Sustenido',
  manualCustos: 'Custos',
}
export const extraBars = { virgula: '`', bar1: ';1', bar2: ';2', bar3: ';3', bar6: ';6' } as const
export const barLabels = {
  virgula: 'Vírgula',
  bar1: 'Dom. 1',
  bar2: 'Dom. 2',
  bar3: 'Dom. 3',
  bar6: 'Dom. 6',
}
export const shapeLabels: Record<string, string> = {
  reversedvirga: 'Virga inv.',
  oriscusscapus: 'Scapus',
  quadratum: 'Quadratum',
  quilismaquadratum: 'Quil. quad.',
  lineapunctum: 'Linea',
}
