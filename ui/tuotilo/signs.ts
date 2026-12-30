export type RhythmSign =
  | "episema"
  | "quilisma"
  | "preQuilisma"
  | "currentes"
  | "initioDebilis"
  | "liqAug"
  | "liqDim"
  | "oriscus"
  | "strophae";

export interface SyllableRhythm {
  pitches: string[];              // minúsculas, na ordem; repercussões PRESERVADAS
  signs: RhythmSign[];            // união dos sinais da sílaba (sem duplicatas)
  perPitchSigns: RhythmSign[][];  // paralelo a pitches — FONTE para a timeline
  perPitchAlt: number[];          // semitons por nota: -1 (bemol) | 0 (natural) | +1 (sustenido)
  aligned: boolean;               // false se algum segmento caiu no fallback D3
  accented: boolean;              // vogal com acento gráfico no TEXTO da sílaba
  divisio: "minima" | "minor" | "maior" | "finalis" | null;
  wordFinal: boolean;
}

