import type { SyllableRhythm, RhythmSign } from './tuotilo/signs'
import { buildTimeline } from './tuotilo/timeline'
import { computeTimedNotes } from './tuotilo/duration'
import { DEFAULT_PROFILE } from './tuotilo/profile'
import { alignSegment } from './tuotilo/nabc-align'
import { computed, ref, watch, type Ref } from 'vue'
import type { Group, Note, Range } from './model'

/** Respiração de cada barra, em tempos. As outras, como a mínima e a vírgula, não param o canto. */
function rest(sign: string) {
  if (sign === '::') return 2
  if (sign.startsWith(':')) return 1
  return sign.startsWith(';') ? 0.5 : 0
}
/** A pausa depois de cada nota. Entre duas notas vale a maior barra, e não a soma. */
export function breaths(groups: Group[]) {
  const found = new Map<number, number>()
  let last: number | undefined
  for (const symbol of groups.flatMap((group) => group.symbols)) {
    if (symbol.kind === 'note') last = symbol.index
    else if (symbol.kind === 'division' && last !== undefined)
      found.set(last, Math.max(found.get(last) ?? 0, rest(symbol.sign)))
  }
  return found
}

// O modelo de alturas do editor já resolve claves e acidentes. Só importamos
// as durações, sem deixar uma leitura ambígua deslocar as próximas sílabas.
export function interpretedNotes(groups: Group[], tempo: number) {
  const indices: number[] = []
  const syllables = groups.map((group, i) => {
    const notes = group.symbols.filter((s): s is Note => s.kind === 'note' && !s.overlay)
    indices.push(...notes.map((n) => n.index))
    const rhythm: SyllableRhythm = {
      pitches: [],
      signs: [],
      perPitchAlt: [],
      perPitchSigns: [],
      aligned: true,
      divisio: null,
      accented: /[áéíóúýǽ]/i.test(group.lyric),
      wordFinal: !groups[i + 1]?.joined,
    }
    rhythm.pitches = notes.map((n) => String(n.semitones))
    rhythm.perPitchAlt = notes.map(() => 0)
    rhythm.perPitchSigns = notes.map((note, index) => {
      const signs: RhythmSign[] = []
      if (note.horizontal || note.vertical || note.mora) signs.push('episema')
      if (note.shape.startsWith('Quilisma')) signs.push('quilisma')
      if (notes[index + 1]?.shape.startsWith('Quilisma')) signs.push('preQuilisma')
      if (note.shape.includes('Inclinatum')) signs.push('currentes')
      if (note.shape.includes('Stropha')) signs.push('strophae')
      if (note.shape.startsWith('Oriscus')) signs.push('oriscus')
      if (note.onset === 'InitioDebilis') signs.push('initioDebilis')
      if (note.liquescence) signs.push(note.liquescence === 'Deminutus' ? 'liqDim' : 'liqAug')
      return signs
    })
    for (const segment of group.segments ?? []) {
      const layer = segment.fields[0]
      if (!layer || !segment.count) continue
      const aligned = alignSegment(segment.count, layer)
      rhythm.aligned &&= aligned.aligned
      for (const [offset, additions] of aligned.perNote.entries()) {
        const at = notes.findIndex((n) => n.index === segment.first + offset)
        if (at >= 0)
          rhythm.perPitchSigns[at] = [...new Set([...rhythm.perPitchSigns[at], ...additions])]
      }
    }
    for (const s of group.symbols)
      if (s.kind === 'division') {
        rhythm.divisio =
          s.sign === '::'
            ? 'finalis'
            : s.sign.startsWith(':')
              ? 'maior'
              : s.sign.startsWith(';')
                ? 'minor'
                : 'minima'
      }
    rhythm.signs = [...new Set(rhythm.perPitchSigns.flat())]
    return rhythm
  })
  const profile = { ...DEFAULT_PROFILE, baseMs: 60000 / tempo }
  const timed = computeTimedNotes(buildTimeline(syllables), profile, 1, 'interpretado')
  return new Map(timed.notes.map((n) => [indices[n.idx], n]))
}

export function usePlayback(
  notes: Ref<Note[]>,
  groups: () => Group[],
  selected: Ref<number>,
  transpose: Ref<number>,
  initialTempo = 90,
  interpret = () => false,
) {
  const pauses = computed(() => breaths(groups()))
  const playing = ref(false)
  const tempo = ref(initialTempo)
  const factors = computed(() => interpretedNotes(groups(), tempo.value))
  let audio: AudioContext | undefined
  let timer: ReturnType<typeof setTimeout>
  const tones = new Set<OscillatorNode>()

  // Cada parada invalida um início que ainda aguarda o áudio.
  let generation = 0

  function stop() {
    generation++
    playing.value = false
    clearTimeout(timer)
    for (const tone of tones) tone.stop()
    tones.clear()
  }
  function sound(note: Note, duration: number) {
    if (!audio) return
    const start = audio.currentTime
    const volume = audio.createGain()
    volume.gain.setValueAtTime(0, start)
    volume.gain.linearRampToValueAtTime(0.15, start + 0.035)
    volume.gain.linearRampToValueAtTime(0, start + duration)
    const tone = audio.createOscillator()
    tones.add(tone)
    tone.onended = () => tones.delete(tone)
    tone.frequency.value = 261.63 * 2 ** ((note.semitones + transpose.value) / 12)
    tone.connect(volume).connect(audio.destination)
    tone.start()
    tone.stop(start + duration)
  }
  function play(index: number, range?: Range) {
    if (range && index > range.last) return stop()
    const note = notes.value[index]
    if (!note) return stop()
    if (!range) selected.value = index
    const beat = 60 / tempo.value
    const timing = interpret() ? factors.value.get(index) : undefined
    const duration = timing ? timing.ms / 1000 : (note.mora ? 2 : 1) * beat
    sound(note, duration)
    while (notes.value[index].overlay && notes.value[index + 1] && (!range || index < range.last)) {
      sound(notes.value[++index], duration)
    }
    // Depois da última nota não há o que esperar.
    const more = index + 1 < notes.value.length && (!range || index < range.last)
    const pause = more
      ? timing
        ? timing.pauseAfterMs / 1000
        : (pauses.value.get(index) ?? 0) * beat
      : 0
    timer = setTimeout(() => play(index + 1, range), (duration + pause) * 1000)
  }
  // O WebKit precisa da ativação do clique antes da resposta do Rust.
  async function enableAudio() {
    audio ??= new AudioContext()
    await audio.resume()
  }
  async function audition(result: Promise<Note | undefined>) {
    const [note] = await Promise.all([result, enableAudio()])
    if (note && note === notes.value[selected.value] && !playing.value) sound(note, 0.35)
  }
  async function toggle(range?: Range) {
    if (playing.value) return stop()
    if (!notes.value.length) return
    const mine = ++generation
    await enableAudio()
    if (mine !== generation) return
    playing.value = true
    play(range?.first ?? (selected.value === notes.value.length - 1 ? 0 : selected.value), range)
  }
  watch(notes, stop)
  return { playing, tempo, toggle, stop, audition }
}
