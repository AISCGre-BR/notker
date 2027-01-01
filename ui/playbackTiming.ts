import type { SyllableRhythm, RhythmSign } from './tuotilo/signs'
import { buildTimeline } from './tuotilo/timeline'
import { computeTimedNotes } from './tuotilo/duration'
import { DEFAULT_PROFILE } from './tuotilo/profile'
import { alignSegment } from './tuotilo/nabc-align'
import type { Group, Note } from './model'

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
