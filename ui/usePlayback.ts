import type { SyllableRhythm, RhythmSign } from './tuotilo/signs'
import { buildTimeline } from './tuotilo/timeline'
import { computeTimedNotes } from './tuotilo/duration'
import { DEFAULT_PROFILE } from './tuotilo/profile'
import { alignSegment } from './tuotilo/nabc-align'
import { computed, ref, watch, type Ref } from 'vue'
import type { Group, Note, Range } from './model'
import { createTimbres, organRegister, type Timbre, type PlaybackSource } from './playbackTimbres'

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

/** Cifra efetiva em cada nota: a da sílaba vale a partir da primeira nota,
 * e uma cifra por nota tem precedência. A anterior se mantém até nova indicação.
 * Uma cifra não interpretável pelo modelo interrompe o acompanhamento. */
export function chordTimeline(groups: Group[]) {
  const timeline = new Map<number, number[]>()
  let active: number[] | undefined
  for (const group of groups) {
    let first = true
    for (const note of group.symbols) {
      if (note.kind !== 'note') continue
      if (first && group.chord) active = group.chord.voicing
      first = false
      if (note.chord) active = note.chord.voicing
      if (active?.length) timeline.set(note.index, active)
    }
  }
  return timeline
}

export function usePlayback(
  notes: Ref<Note[]>,
  groups: () => Group[],
  selected: Ref<number>,
  transpose: Ref<number>,
  initialTempo = 90,
  interpret = () => false,
  chordsEnabled = () => false,
  chordVolume = () => 1,
) {
  const pauses = computed(() => breaths(groups()))
  const playing = ref(false)
  const tempo = ref(initialTempo)
  const factors = computed(() => interpretedNotes(groups(), tempo.value))
  const chords = computed(() => chordTimeline(groups()))
  const canPlayChords = computed(() => chords.value.size > 0)
  let audio: AudioContext | undefined
  let timbres: ReturnType<typeof createTimbres> | undefined
  let organGain: GainNode | undefined
  const organLevel = () => Math.max(0, Math.min(2, chordVolume()))
  let timer: ReturnType<typeof setTimeout>
  const tones = new Set<PlaybackSource>()
  const organTones = new Set<PlaybackSource>()
  type Tone = {
    node: PlaybackSource; sampled: boolean; volume: GainNode; level: number; start: number
    pitch: number
    retune: (from: number, to: number, at: number, transition: number) => void
  }
  let heldVoice: (Tone & { reattack: boolean }) | undefined
  let heldChord: { pitches: number[]; voices: Tone[] } | undefined

  // Cada parada invalida um início que ainda aguarda o áudio.
  let generation = 0
  let auditionRequest = 0

  function stop(preserveAudition = false) {
    generation++
    if (!preserveAudition) auditionRequest++
    playing.value = false
    clearTimeout(timer)
    for (const tone of tones) tone.stop()
    tones.clear()
    organTones.clear()
    heldChord = undefined
    heldVoice = undefined
  }
  function startTone(semitones: number, timbre: Timbre, level: number, attack: number, register?: readonly [number, number]): Tone {
    const ctx = audio!
    const start = ctx.currentTime
    if (timbre === 'organ' && !organGain) {
      organGain = ctx.createGain()
      organGain.gain.value = organLevel()
      organGain.connect(ctx.destination)
    }
    const { node, sampled, retune } = timbres!.create(timbre, semitones, register)
    const layerLevel = level * (!sampled && timbre === 'voice' ? 0.42 : 1)
    const volume = ctx.createGain()
    volume.gain.setValueAtTime(0, start)
    volume.gain.linearRampToValueAtTime(layerLevel, start + attack)
    tones.add(node)
    if (timbre === 'organ') organTones.add(node)
    node.onended = () => {
      tones.delete(node)
      organTones.delete(node)
      // Não reutilize uma voz encerrada quando a UI foi suspensa.
      if (heldChord?.voices.some(voice => voice.node === node)) heldChord = undefined
      if (heldVoice?.node === node) heldVoice = undefined
      node.disconnect?.()
      volume.disconnect?.()
    }
    node.connect(volume).connect(timbre === 'organ' ? organGain! : ctx.destination)
    node.start(start)
    return { node, sampled, volume, level: layerLevel, start, pitch: semitones, retune }
  }
  function finishVoice(tone: Tone, duration: number) {
    const start = audio!.currentTime
    const end = start + duration
    const release = Math.min(0.085, duration * 0.25)
    tone.volume.gain.setValueAtTime(tone.level, end - release)
    tone.volume.gain.linearRampToValueAtTime(0, end)
    tone.node.stop(end)
  }
  // Audição de edição e notas sobrepostas são independentes da voz principal.
  function sound(note: Note, duration: number) {
    if (!audio) return
    const attack = Math.min(0.045, duration * 0.2)
    const tone = startTone(note.semitones + transpose.value, 'voice', 0.50, attack)
    finishVoice(tone, duration)
  }
  function sing(note: Note, duration: number, boundary: boolean, repeatNext: boolean,
    register?: readonly [number, number]) {
    if (!audio) return
    const now = audio.currentTime
    const pitch = note.semitones + transpose.value
    if (!heldVoice) {
      heldVoice = {
        ...startTone(pitch, 'voice', 0.50, Math.min(0.045, duration * 0.2), register),
        reattack: false,
      }
    } else {
      const voice = heldVoice
      if (voice.pitch !== pitch) {
        // Continuar no mesmo ponto do loop, sem fechar o envelope.
        voice.retune(voice.pitch, pitch, now, Math.min(0.012, duration * 0.1))
        voice.pitch = pitch
      }
      if (voice.reattack) {
        // A nota anterior já fez a soltura. Um novo ataque na mesma altura
        // marca a repercussão, sem inserir um tempo de respiração.
        voice.volume.gain.setValueAtTime(0, now)
        voice.volume.gain.linearRampToValueAtTime(voice.level, now + Math.min(0.032, duration * 0.2))
        voice.reattack = false
      }
    }
    if (boundary) {
      finishVoice(heldVoice, duration)
      heldVoice = undefined
    } else {
      if (repeatNext) {
        // Preparar o reataque antes da próxima nota, não atrasá-la.
        // O mesmo buffer continua em execução (inclusive durante a repercussão).
        const end = now + duration
        heldVoice.volume.gain.setValueAtTime(heldVoice.level, end - Math.min(0.028, duration * 0.2))
        heldVoice.volume.gain.linearRampToValueAtTime(0, end)
        heldVoice.reattack = true
      }
      // Renova o limite de segurança: se a UI for suspensa não fica cantando.
      heldVoice.node.stop(now + duration + 0.25)
    }
  }
  function releaseChord(end: number) {
    if (!heldChord || !audio) return
    const now = audio.currentTime
    for (const { node, volume, level, start } of heldChord.voices) {
      const release = Math.max(now, start + 0.025, end - 0.035)
      const finish = Math.max(release + 0.005, end)
      volume.gain.setValueAtTime(level, release)
      volume.gain.linearRampToValueAtTime(0, finish)
      node.stop(finish)
    }
    heldChord = undefined
  }
  function silenceChords() {
    // Inclui acordes cuja soltura já estava agendada antes de uma barra.
    for (const node of organTones) node.stop()
    organTones.clear()
    heldChord = undefined
  }
  function accompany(index: number, duration: number, boundary: boolean) {
    if (!audio) return
    const pitches = chordsEnabled()
      ? organRegister(chords.value.get(index) ?? [], transpose.value)
      : []
    const same = heldChord && pitches.length === heldChord.pitches.length
      && pitches.every((pitch, i) => pitch === heldChord!.pitches[i])
    if (!same) {
      releaseChord(audio.currentTime + 0.035)
      if (pitches.length) {
        // A soma do acompanhamento deve ficar bem abaixo da voz.
        const volume = 0.09 / pitches.length
        heldChord = { pitches, voices: pitches.map(pitch => startTone(pitch, 'organ', volume, 0.025)) }
      }
    }
    if (boundary) releaseChord(audio.currentTime + duration)
    // O próximo pulso renova esse limite. Se o timer da UI ficar suspenso,
    // o órgão não fica preso indefinidamente; a respiração já tem fim exato.
    else for (const { node } of heldChord?.voices ?? [])
      node.stop(audio.currentTime + duration + 0.25)
  }
  // Uma unidade de reprodução: primeira nota, sobreposições, duração e
  // eventual respiração. A mesma leitura delimita registro e reprodução.
  function pulse(index: number, range?: Range) {
    if (range && index > range.last) return
    const note = notes.value[index]
    if (!note) return
    const beat = 60 / tempo.value
    const timing = interpret() ? factors.value.get(index) : undefined
    const duration = timing ? timing.ms / 1000 : (note.mora ? 2 : 1) * beat
    const overlays: Note[] = []
    while (notes.value[index].overlay && notes.value[index + 1] && (!range || index < range.last)) {
      overlays.push(notes.value[++index])
    }
    // Depois da última nota não há o que esperar.
    const more = index + 1 < notes.value.length && (!range || index < range.last)
    const pause = more
      ? timing
        ? timing.pauseAfterMs / 1000
        : (pauses.value.get(index) ?? 0) * beat
      : 0
    return { note, overlays, last: index, duration, pause, boundary: !more || pause > 0 }
  }
  function phraseRegister(first: NonNullable<ReturnType<typeof pulse>>, range?: Range): readonly [number, number] {
    let low = first.note.semitones, high = low
    let current = first
    while (!current.boundary) {
      const next = pulse(current.last + 1, range)
      if (!next) break
      low = Math.min(low, next.note.semitones)
      high = Math.max(high, next.note.semitones)
      current = next
    }
    return [low + transpose.value, high + transpose.value]
  }
  function play(index: number, range?: Range) {
    const current = pulse(index, range)
    if (!current) return stop()
    if (!range) selected.value = index
    const { note, overlays, last, duration, pause, boundary } = current
    const repeatNext = !boundary && notes.value[last + 1]?.semitones === note.semitones
    // A escolha vale para a frase inteira, mesmo ao passar pelo fá/sol.
    // Só uma respiração (ou começar um novo trecho) permite outro registro.
    const register = heldVoice ? undefined : phraseRegister(current, range)
    sing(note, duration, boundary, repeatNext, register)
    for (const overlay of overlays) sound(overlay, duration)
    accompany(last, duration, boundary)
    timer = setTimeout(() => play(last + 1, range), (duration + pause) * 1000)
  }
  // O WebKit precisa da ativação do clique antes da resposta do Rust.
  async function enableAudio() {
    if (!audio) {
      audio = new AudioContext()
      timbres = createTimbres(audio)
    }
    await Promise.all([audio.resume(), timbres!.prepare()])
  }
  async function audition(result: Promise<Note | undefined>) {
    const mine = ++auditionRequest
    const [note] = await Promise.all([result, enableAudio()])
    if (mine === auditionRequest && note && note === notes.value[selected.value] && !playing.value) sound(note, 0.35)
  }
  async function toggle(range?: Range) {
    if (playing.value) return stop()
    if (!notes.value.length) return
    const mine = ++generation
    auditionRequest++
    await enableAudio()
    if (mine !== generation) return
    playing.value = true
    play(range?.first ?? (selected.value === notes.value.length - 1 ? 0 : selected.value), range)
  }
  // Uma edição já solicitou a audição antes de a nova revisão chegar.
  watch(notes, () => stop(true), { flush: 'sync' })
  watch(chordsEnabled, enabled => { if (!enabled) silenceChords() }, { flush: 'sync' })
  watch(chordVolume, () => {
    if (!organGain || !audio) return
    const gain = organGain.gain
    // Smooth gain changes, including the chord currently being held.
    if (gain.setTargetAtTime) gain.setTargetAtTime(organLevel(), audio.currentTime, 0.015)
    else gain.value = organLevel()
  }, { flush: 'sync' })
  return { playing, tempo, toggle, stop, audition, canPlayChords }
}
