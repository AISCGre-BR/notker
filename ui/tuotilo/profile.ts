/** Perfil rítmico do Tuotilo — perfil de referência; fatores em decimais
 *  irregulares (decisão D-23: nada de 1,5/2,0 — semiologia, não mensuralismo). */
export interface RhythmProfile {
  baseMs: number;                       // valor silábico de referência
  factors: {
    episema: number; preQuilisma: number; quilisma: number;
    wordFinal: number;
    divisioMinima: number; divisioMinor: number; divisioMaior: number; divisioFinalis: number;
    currentes: number; initioDebilis: number;
    // sinais adicionais (fonte NABC / formas neumáticas)
    oriscus: number; liqAug: number; liqDim: number; strophae: number;
    // unísono silábico / recitação — run ≥3 sílabas de 1 nota na mesma altura (D-23)
    recitation: number;
    recitationTonic: number;  // realce da sílaba tônica DENTRO de um run de récita
  };
  caps: { sign: number; incisum: number; phrase: number }; // tetos de saturação por nível
  jitterSigma: number;                  // fração de D (ex.: 0.04)
  pauseBeats: { minima: number; minor: number; maior: number; finalis: number }; // pausa pós-divisio (× baseMs)
}
export const DEFAULT_PROFILE: RhythmProfile = {
  baseMs: 380,
  factors: { episema: 1.31, preQuilisma: 1.27, quilisma: 0.92,
    wordFinal: 1.12,
    divisioMinima: 1.21, divisioMinor: 1.34, divisioMaior: 1.52, divisioFinalis: 1.78,
    currentes: 0.86, initioDebilis: 0.88,
    // valores em decimais irregulares: semiologia, não mensuralismo (D-23)
    oriscus: 0.93, liqAug: 1.24, liqDim: 0.84, strophae: 0.91,
    // recitação silábica em corda flui mais ligeira que o valor pleno (D-23)
    recitation: 0.83,
    recitationTonic: 1.18 },
  caps: { sign: 1.35, incisum: 1.7, phrase: 2.05 },
  jitterSigma: 0.04,
  pauseBeats: { minima: 0.2, minor: 0.45, maior: 0.95, finalis: 1.6 },
};
export function validateProfile(p: RhythmProfile): boolean {
  return p.baseMs > 0 && p.caps.sign < p.caps.incisum && p.caps.incisum < p.caps.phrase
    && Object.values(p.factors).every((v) => v > 0 && v < 3);
}
