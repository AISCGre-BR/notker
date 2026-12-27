// Cada texto da folha reúne fonte, tamanho e cor. O painel e os diálogos usam as mesmas linhas.
export const textStyles = {
  title: { label: 'Título', font: 'titleFont', size: 'titleSize', color: 'titleColor' },
  subtitle: { label: 'Subtítulo', font: 'subtitleFont', size: 'subtitleSize', color: 'subtitleColor' },
  commentary: {
    label: 'Referência',
    font: 'commentaryFont',
    size: 'commentarySize',
    color: 'commentaryColor',
  },
  mode: { label: 'Modo', font: 'modeFont', size: 'modeSize', color: 'modeColor' },
  lyric: { label: 'Letra', font: 'textFont', size: 'textSize', color: 'textColor' },
  initial: { label: 'Capitular', font: 'initialFont', size: 'initialSize', color: 'initialColor' },
  above: { label: 'Texto acima da pauta', font: 'aboveFont', size: 'aboveSize', color: 'aboveColor' },
} as const
export type TextRole = keyof typeof textStyles
/** Os que aparecem uma vez na folha e têm um menu só deles. */
export const sheetTexts = ['title', 'subtitle', 'commentary', 'mode', 'initial'] as const
export type SheetText = (typeof sheetTexts)[number]
export type SheetTextTarget = { role: SheetText; x: number; y: number }
