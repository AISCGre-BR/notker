// Os intervalos se referem ao texto original. Nunca reescreva o campo inteiro
// a partir do nome normalizado de um glifo (ele pode ter vários aliases).
export const heights = 'abcdefghijklmnp'
const modifiers = 'MSG-><~'
type Base = { level: number; heightAt: number; explicit: boolean }
export type NabcUnit = {
  start: number
  end: number
  code: string
  key: string
  bases: Base[]
  additions: { code: string; at: number }[]
}

export function readUnit(source: string, start: number): NabcUnit {
  const base = /([a-z]{2})([MSG><~-]*)([1-9]?)(?:h([a-np]))?/y
  const addition = /(?:pp|su)[tuvwxyqnz]?[1-9]|l[st][a-z+\-]+[1-9]/y
  const bases: Base[] = []
  const additions: NabcUnit['additions'] = []
  let end = start,
    key = ''
  do {
    if (key) end++
    base.lastIndex = end
    const part = base.exec(source)
    if (!part) {
      key = ''
      const code = source.codePointAt(end)
      if (code !== undefined) end += code > 65535 ? 2 : 1
      break
    }
    end = base.lastIndex
    const level = heights.indexOf(part[4] ?? 'f')
    const name =
      part[1] +
      Array.from(modifiers)
        .filter((m) => part[2].includes(m))
        .join('') +
      part[3]
    const relative = 5 + level - (bases[0]?.level ?? level)
    key +=
      (bases.length ? '!' : '') + name + (relative === 5 ? '' : 'h' + (heights[relative] ?? '?'))
    bases.push({ level, heightAt: end - start - (part[4] ? 2 : 0), explicit: !!part[4] })
  } while (source[end] === '!')
  while (key) {
    addition.lastIndex = end
    const code = addition.exec(source)?.[0]
    if (!code) break
    additions.push({ code, at: end - start })
    end = addition.lastIndex
  }
  return { start, end, code: source.slice(start, end), key, bases, additions }
}

export function replaceUnit(source: string, unit: NabcUnit, code: string) {
  return source.slice(0, unit.start) + code + source.slice(unit.end)
}

export function changeAddition(unit: NabcUnit, index: number, code: string) {
  const part = unit.additions[index]
  if (!part) return unit.code + code
  return unit.code.slice(0, part.at) + code + unit.code.slice(part.at + part.code.length)
}

// Em uma ligadura, transponha todas as bases pelo mesmo número de graus.
// Não trunque uma base isolada nem perca a variante determinada pelo intervalo.
export function moveUnit(source: string, unit: NabcUnit, dx: number, dy: number) {
  if (!unit.key || (!dx && !dy)) return source
  let code = unit.code
  if (dy) {
    for (let i = unit.bases.length - 1; i >= 0; i--) {
      const { level, heightAt, explicit } = unit.bases[i]
      const h = heights[level + dy]
      if (!h) return
      code =
        code.slice(0, heightAt) +
        (h === 'f' ? '' : 'h' + h) +
        code.slice(heightAt + (explicit ? 2 : 0))
    }
  }
  // Compense o espaço do outro lado para não arrastar os neumas seguintes.
  const pos = dx > 0 ? '/' : '\x60'
  const neg = dx > 0 ? '\x60' : '/'
  let before = source.slice(0, unit.start)
  let after = source.slice(unit.end)
  for (let i = 0; i < Math.abs(dx); i++) {
    before = before.endsWith(neg) ? before.slice(0, -1) : before + pos
    after = after.startsWith(pos) ? after.slice(1) : neg + after
  }
  return before + code + after
}
