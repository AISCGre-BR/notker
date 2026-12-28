// Ícones com os sinais da própria pauta. Os contornos cheios vêm da Greciliae e, no
// porrectus de São Galo, da gregall, as mesmas fontes que desenham a partitura.
import { h, type FunctionalComponent } from 'vue'

type Drawing = {
  /** Contorno cheio, tirado da fonte. */
  ink?: string
  /** Linhas da pauta, mais leves. */
  staff?: string
  line?: string
}
const icon =
  ({ ink, staff, line }: Drawing): FunctionalComponent =>
  () =>
    h(
      'svg',
      {
        class: 'lucide',
        viewBox: '0 0 24 24',
        width: 24,
        height: 24,
        fill: 'none',
        stroke: 'currentColor',
        'stroke-linecap': 'round',
        'stroke-linejoin': 'round',
        'aria-hidden': 'true',
      },
      [
        staff && h('path', { d: staff, 'stroke-width': 1, 'stroke-opacity': 0.55 }),
        ink && h('path', { d: ink, fill: 'currentColor', stroke: 'none' }),
        line && h('path', { d: line, 'stroke-width': 2 }),
      ],
    )

export const VirgaIcon = icon({
  ink: 'M8.07 3.78Q8.07 1.5 12 1.5Q15.93 1.5 15.93 3.78L15.93 12.78L15.93 19.66L15.93 19.99L15.93 21.5Q15.93 22.36 15.41 22.5Q15.27 22.5 15.22 22.45Q15.18 22.41 15.15 22.19Q15.13 21.98 15.1 21.55Q15.08 21.13 15.08 20.27L15.08 19.99L15.08 19.66L15.08 11.03Q13.9 9.99 12 9.99Q9.3 9.99 8.07 11.22L8.07 3.78Z',
})
/** Punctum com mora vocis e episema horizontal. */
export const RhythmIcon = icon({
  ink: 'M8.43 8.21Q14 8.21 14 11.32L14 21.79Q12.21 19.94 8.5 19.94Q4.79 19.94 3 21.79L3 11.32Q3 8.21 8.43 8.21ZM17.7 15a2.1 2.1 0 1 0 4.2 0a2.1 2.1 0 1 0-4.2 0Z',
  line: 'M3 5H14',
})
const punctum =
  'M11.94 9.83Q17 9.83 17 12.66L17 22.17Q15.37 20.49 12 20.49Q8.63 20.49 7 22.17L7 12.66Q7 9.83 11.94 9.83Z'
/** Punctum com a cauda da liquescência. */
export const LiquescenceIcon = icon({ ink: punctum, line: 'M17 13V4Q17 2 15 2' })
/** Punctum com acento. */
export const MarkIcon = icon({ ink: punctum, line: 'M10.5 6L14 2' })
/** Porrectus de São Galo. */
export const PorrectusIcon = icon({
  ink: 'M1.22 17.61Q1 17.4 1 17.09Q1 16.84 1.13 16.55Q2.64 12.99 9.98 6.39Q10.39 6.02 10.87 6.02Q11.25 6.02 11.66 6.24Q12.38 6.64 12.38 7.42Q12.38 7.53 12.36 7.66Q12.01 10.29 10.8 12.73Q10.63 13.04 10.63 13.32Q10.63 13.56 10.76 13.77Q10.87 13.96 11.1 13.96Q11.38 13.96 11.84 13.62Q14.13 11.93 21.45 7.92Q22.05 7.59 22.4 7.59Q22.63 7.59 22.76 7.73Q23 7.99 23 8.39Q23 8.8 22.72 9.34Q22.29 10.17 21.38 10.42Q21.27 10.45 21.16 10.45Q20.76 10.45 20.67 9.9Q20.63 9.67 20.41 9.67Q20.17 9.67 19.67 9.97Q12.46 14.2 11.25 15.41Q10.72 15.93 9.38 16.3Q9.01 16.41 8.75 16.41Q8.27 16.41 8.23 16.01Q8.23 15.97 8.23 15.93Q8.23 15.48 8.6 14.7Q10.33 11.03 10.44 9.95Q10.46 9.73 10.46 9.5Q10.46 9.04 10.35 8.59Q10.22 8.07 9.77 8.07Q9.66 8.07 9.53 8.11Q9.46 8.13 8.6 8.89Q3.46 13.47 3.38 16.86Q3.37 17.64 2.6 17.91Q2.36 17.98 2.14 17.98Q1.63 17.98 1.22 17.61Z',
})
/** Divisio finalis. */
export const BarsIcon = icon({
  staff: 'M1.5 4.5H22.5M1.5 9.5H22.5M1.5 14.5H22.5M1.5 19.5H22.5',
  line: 'M10 4.5V19.5M15 4.5V19.5',
})
export const VirgulaIcon = icon({
  staff: 'M1.5 9.5H22.5M1.5 14.5H22.5M1.5 19.5H22.5',
  ink: 'M9.07 3.97Q9.07 1.5 11.76 1.5Q12.24 1.5 12.86 1.74Q13.48 1.98 14.14 2.54Q14.8 3.09 15.22 4.23Q15.64 5.38 15.64 6.92Q15.64 12.91 8.58 14.5Q8.36 14.28 8.36 13.79Q8.36 13.71 8.41 13.66Q13.17 11.5 13.17 8.59Q13.17 7.63 12.9 6.96Q12.64 6.3 12.13 5.97Q11.63 5.64 11.18 5.49Q10.74 5.33 10.08 5.2Q9.07 5.11 9.07 3.97Z',
})
/** Bemol e custos. */
export const AccidentalIcon = icon({
  ink: 'M5.19 9.83Q7.46 9.83 9.32 11.07Q11.18 12.31 11.18 13.5Q11.18 21.5 11.08 21.5Q6.12 21.5 3.13 18.35Q2.82 10.71 2.82 8.33Q2.82 8.33 2.82 3.89Q2.82 2.5 3.49 2.5Q4.06 2.5 4.06 3.84L3.9 15.3Q6.69 18.4 9.17 18.4Q10.36 18.4 10.36 17.16Q10.36 16.13 9.84 15.51Q9.32 14.89 7.46 13.81L5.19 12.52L5.19 9.83ZM16.98 19.96L16.98 12.5Q17.56 13 18.02 13.17Q18.48 13.33 19.35 13.33L19.35 2.79Q19.35 2 19.65 2Q19.65 2 19.69 2Q20.02 2.04 20.02 3.33L20.02 22Q16.98 21.54 16.98 19.96Z',
})
/** Clave de dó. */
export const ClefIcon = icon({
  staff: 'M1.5 7H22.5M1.5 12H22.5M1.5 17H22.5',
  ink: 'M4.9 18.04L4.9 5.85Q4.9 3.98 5.98 2.99Q7.07 2 8.93 2Q9.98 2.04 10.54 2.54Q11.1 3.05 11.1 3.83L11.1 10.41L10.73 10.07Q9.64 9.1 7.96 9.1Q6.84 9.1 6.06 9.93Q5.27 10.75 5.27 11.94Q5.27 13.14 6.06 13.96Q6.84 14.79 7.96 14.79Q9.68 14.79 10.73 13.89L11.1 13.51L11.1 20.13Q11.1 21.03 10.47 21.51Q9.83 22 8.93 22Q7.07 21.96 5.98 20.93Q4.9 19.91 4.9 18.04Z',
})
export const ScoreIcon = icon({
  staff: 'M1.5 4.5H22.5M1.5 9.5H22.5M1.5 14.5H22.5M1.5 19.5H22.5',
  ink: 'M5.97 11.29Q8.6 11.29 8.6 12.76L8.6 17.71Q7.75 16.83 6 16.83Q4.25 16.83 3.4 17.71L3.4 12.76Q3.4 11.29 5.97 11.29ZM11.97 6.29Q14.6 6.29 14.6 7.76L14.6 12.71Q13.75 11.83 12 11.83Q10.25 11.83 9.4 12.71L9.4 7.76Q9.4 6.29 11.97 6.29ZM17.97 8.79Q20.6 8.79 20.6 10.26L20.6 15.21Q19.75 14.33 18 14.33Q16.25 14.33 15.4 15.21L15.4 10.26Q15.4 8.79 17.97 8.79Z',
})
export const TitleIcon = icon({
  line: 'M6 4H18',
  staff: 'M1.5 11H22.5M1.5 15.5H22.5M1.5 20H22.5',
})
/** Texto sobre a pauta. */
export const AboveIcon = icon({
  line: 'M8 2.5H16M12 2.5V10',
  staff: 'M1.5 14H22.5M1.5 18H22.5M1.5 22H22.5',
})
/** Vista Texto. */
export const TextIcon = icon({ line: 'M5 4.5H19M12 4.5V20' })
/** Vista Moderna: uma nota redonda na pauta de cinco linhas. */
export const ModernIcon = icon({
  staff: 'M1.5 4H22.5M1.5 8H22.5M1.5 12H22.5M1.5 16H22.5M1.5 20H22.5',
  ink: 'M8.6 17.6C5.6 17.6 5 15.3 6.6 13C8.4 10.4 12 8.4 15.2 8.4C18.4 8.4 19 10.7 17.4 13C15.6 15.6 12 17.6 8.6 17.6Z',
})
/** Letra sob a pauta. */
export const LyricIcon = icon({
  staff: 'M1.5 2.5H22.5M1.5 6.5H22.5',
  line: 'M6.5 21.5L12 10.5L17.5 21.5M8.7 17.5H15.3',
})
export const InsertIcon = icon({
  ink: 'M4.25 4.17Q4.25 2 8 2Q11.75 2 11.75 4.17L11.75 12.74L11.75 19.29L11.75 19.61L11.75 21.05Q11.75 21.86 11.25 22Q11.12 22 11.07 21.95Q11.02 21.91 11 21.71Q10.98 21.5 10.96 21.1Q10.93 20.69 10.93 19.88L10.93 19.61L10.93 19.29L10.93 11.07Q9.81 10.08 8 10.08Q5.43 10.08 4.25 11.26L4.25 4.17Z',
  line: 'M18 5V13M14 9H22',
})
export const AddNoteIcon = icon({
  ink: 'M6.94 7.83Q12 7.83 12 10.66L12 20.17Q10.37 18.49 7 18.49Q3.63 18.49 2 20.17L2 10.66Q2 7.83 6.94 7.83Z',
  line: 'M18 10V18M14 14H22',
})
export const NoteUpIcon = icon({
  ink: 'M6.44 8.83Q11.5 8.83 11.5 11.66L11.5 21.17Q9.87 19.49 6.5 19.49Q3.13 19.49 1.5 21.17L1.5 11.66Q1.5 8.83 6.44 8.83Z',
  line: 'M18 20V5M14 9L18 5L22 9',
})
export const NoteDownIcon = icon({
  ink: 'M6.44 2.83Q11.5 2.83 11.5 5.66L11.5 15.17Q9.87 13.49 6.5 13.49Q3.13 13.49 1.5 15.17L1.5 5.66Q1.5 2.83 6.44 2.83Z',
  line: 'M18 4V19M14 15L18 19L22 15',
})
