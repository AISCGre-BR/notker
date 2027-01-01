// Vogal /o/ gravada (VocalSet; veja audio/NOTICE.txt) e registro flautado
// de órgão sintetizado. Síntese vocal original como fallback offline.
import type { Sample } from './playbackSamples'
export const frequency = (semitones: number) => 261.63 * 2 ** (semitones / 12)
export type Timbre = 'voice' | 'organ'
export type PlaybackSource = OscillatorNode | AudioBufferSourceNode

/** Acompanhamento uma oitava acima da realização original, conservando
 * as alturas relativas, inversões e a transposição escolhida na peça.
 * Só o órgão sobe; a melodia continua na altura selecionada. */
export function organRegister(voicing: readonly number[], transpose: number): number[] {
  return voicing.map(pitch => pitch + transpose + 12)
}

const resonance = (hz: number, center: number, width: number) =>
  Math.exp(-0.5 * ((hz - center) / width) ** 2)

export function harmonics(timbre: Timbre, hz: number, sampleRate: number) {
  // Limita harmônicos à faixa audível e à frequência de Nyquist.
  const count = Math.max(1, Math.min(timbre === 'voice' ? 32 : 4, Math.floor(Math.min(12000, sampleRate / 2) / hz)))
  const imaginary = new Float32Array(count + 1)
  // Registro flautado único, próximo de uma onda senoidal, sem misturas.
  const organ = [1, 0.065, 0.02, 0.004]
  for (let n = 1; n <= count; n++) {
    const pitch = hz * n
    imaginary[n] = timbre === 'organ'
      ? organ[n - 1]
      : (0.12 + 1.3 * resonance(pitch, 460, 145)
        + 0.75 * resonance(pitch, 900, 180)
        + 0.13 * resonance(pitch, 2600, 330)) / n ** 1.25
  }
  return { real: new Float32Array(count + 1), imaginary }
}

export function createTimbres(audio: AudioContext) {
  const waves = new Map<string, PeriodicWave>()
  let samples: Sample[] = []
  let loopStart = 0
  let loading: Promise<void> | undefined
  function prepare() {
    if (!audio.decodeAudioData || !audio.createBufferSource) return Promise.resolve()
    return loading ??= import('./playbackSamples').then(async mod => {
      loopStart = mod.loopStart
      samples = await mod.loadSamples(audio)
    }).catch(() => { /* mantém o fallback local */ })
  }
  function oscillator(tone: OscillatorNode, timbre: Timbre, hz: number) {
    // Fallback para WebViews sem ondas periódicas personalizadas.
    tone.type = 'sine'
    if (!audio.createPeriodicWave || !tone.setPeriodicWave) return
    const key = timbre + ':' + hz
    try {
      let wave = waves.get(key)
      if (!wave) {
        const { real, imaginary } = harmonics(timbre, hz, audio.sampleRate)
        wave = audio.createPeriodicWave(real, imaginary)
        waves.set(key, wave)
      }
      tone.setPeriodicWave(wave)
    } catch {
      // A reprodução básica continua mesmo se falhar a criação da onda.
    }
  }
  // Change pitch on a running node without resetting sample position or
  // oscillator phase. A very short ramp avoids a discontinuous derivative.
  function tuner(param: AudioParam, value: (pitch: number) => number, initial: number) {
    param.value = value(initial)
    return (from: number, to: number, at: number, transition: number) => {
      param.setValueAtTime(value(from), at)
      param.linearRampToValueAtTime(value(to), at + transition)
    }
  }
  // Select once at the beginning of the connected phrase, never at a
  // pitch change. Penalize downward transposition a little more: below
  // its recorded register a vowel tends to become excessively dark.
  function chooseSample(register: readonly [number, number]) {
    const [low, high] = register
    const cost = (sample: Sample) => Math.max(1.6 * (sample.root - low), high - sample.root)
    return samples.reduce<Sample | undefined>((best, candidate) =>
      !best || cost(candidate) < cost(best) ? candidate : best, undefined)
  }
  function create(timbre: Timbre, semitones: number, register: readonly [number, number] = [semitones, semitones]) {
    const sample = timbre === 'voice' ? chooseSample(register) : undefined
    if (timbre === 'voice' && sample) {
      try {
        const { root, buffer } = sample
        const node = audio.createBufferSource()
        node.buffer = buffer
        node.loop = true
        node.loopStart = loopStart
        node.loopEnd = buffer.duration
        const retune = tuner(node.playbackRate, pitch => 2 ** ((pitch - root) / 12), semitones)
        return { node, sampled: true, retune }
      } catch {
        // An incompatible buffer must not prevent playback.
      }
    }
    const node = audio.createOscillator()
    const retune = tuner(node.frequency, frequency, semitones)
    oscillator(node, timbre, frequency(semitones))
    return { node, sampled: false, retune }
  }
  return { prepare, create }
}
