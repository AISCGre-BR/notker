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

export function usePlayback(
  notes: Ref<Note[]>,
  groups: () => Group[],
  selected: Ref<number>,
  transpose: Ref<number>,
  initialTempo = 90,
) {
  const pauses = computed(() => breaths(groups()))
  const playing = ref(false)
  const tempo = ref(initialTempo)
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
    const duration = (note.mora ? 2 : 1) * beat
    sound(note, duration)
    while (notes.value[index].overlay && notes.value[index + 1] && (!range || index < range.last)) {
      sound(notes.value[++index], duration)
    }
    // Depois da última nota não há o que esperar.
    const more = index + 1 < notes.value.length && (!range || index < range.last)
    const pause = more ? (pauses.value.get(index) ?? 0) * beat : 0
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
