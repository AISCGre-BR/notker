// Índice vertical de intervalos, independente do DOM. Os intervalos podem
// sobrepor-se e não precisam estar ordenados (Triplex, sinais e textos).
// A ordem original é mantida para reproduzir a prioridade dos cliques e
// a ordem musical da seleção.
type Entry<T> = { item: T; low: number; high: number; order: number }
type Branch = { low: number; high: number; from: number; to: number; left?: Branch; right?: Branch }

export class IntervalIndex<T> {
  private entries: Entry<T>[]
  private root?: Branch
  constructor(
    private items: readonly T[],
    bounds: (item: T) => readonly [number, number],
  ) {
    this.entries = items
      .map((item, order) => {
        const [low, high] = bounds(item)
        return { item, low, high, order }
      })
      .filter((e) => !Number.isNaN(e.low) && !Number.isNaN(e.high) && e.low <= e.high)
      .sort((a, b) => a.low - b.low || a.order - b.order)
    const build = (from: number, to: number): Branch => {
      const low = this.entries[from].low
      if (to - from <= 16) {
        let high = -Infinity
        for (let i = from; i < to; i++) high = Math.max(high, this.entries[i].high)
        return { low, high, from, to }
      }
      const middle = (from + to) >>> 1
      const left = build(from, middle),
        right = build(middle, to)
      return { low, high: Math.max(left.high, right.high), from, to, left, right }
    }
    if (this.entries.length) this.root = build(0, this.entries.length)
  }

  query(low: number, high: number): readonly T[] {
    const root = this.root
    if (!root || low > high || Number.isNaN(low) || Number.isNaN(high)) return []
    // Retângulo abrangendo toda a partitura: não ordenar/alocar novamente.
    if (low <= root.low && high >= root.high && this.entries.length === this.items.length)
      return this.items
    const found: Entry<T>[] = []
    const visit = (branch: Branch) => {
      if (branch.low > high || branch.high < low) return
      if (branch.left && branch.right) {
        visit(branch.left)
        visit(branch.right)
        return
      }
      for (let i = branch.from; i < branch.to; i++) {
        const entry = this.entries[i]
        if (entry.low > high) break
        if (entry.high >= low) found.push(entry)
      }
    }
    visit(root)
    found.sort((a, b) => a.order - b.order)
    return found.map((entry) => entry.item)
  }
}
