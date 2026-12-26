import type { Group } from './model'
import { bareLyric } from './textInk'

export type LyricChange = { group: number; lyric: string; joined: boolean; append?: boolean }

export function lyricFields(groups: Group[]) {
  return groups.flatMap(({ lyric, joined, symbols }, group) => {
    const notes = symbols.filter((s) => s.kind === 'note')
    // Rubricas com texto continuam editáveis, mas não recebem sílabas ao colar.
    const musical = notes.length > 0 || !symbols.length
    if (!musical && !lyric) return []
    return [{ group, lyric: bareLyric(lyric), joined, musical, notes }]
  })
}

export function distribute(text: string, fields: ReturnType<typeof lyricFields>, start: number) {
  const targets = fields.slice(start).filter((field) => field.musical)
  const changes: LyricChange[] = []
  if (!text.trim()) return { changes, error: '' }
  for (const word of text.trim().split(/\s+/)) {
    for (const [i, lyric] of word.split('-').entries()) {
      if (!lyric) return { changes, error: 'Coloque o hífen entre duas sílabas.' }
      if (/[()%]/.test(lyric)) return { changes, error: 'Remova os parênteses e o sinal de %.' }
      const target = targets[changes.length]
      if (!target) return { changes, error: 'O trecho ultrapassa o fim da peça.' }
      const joined = changes.length ? i > 0 : target.joined
      changes.push({ group: target.group, lyric: lyric === '_' ? '' : lyric, joined })
    }
  }
  return { changes, error: '' }
}
