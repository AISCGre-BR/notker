import type { Group, Score } from './model'

/** Projeção derivada, nunca uma edição local do modelo musical. */
export type PagePatch = {
  baseRevision: number
  piece: number
  start: number
  remove: number
  groups: Group[]
}

export function applyPagePatch(pages: Score[], revision: number | undefined, patch: PagePatch) {
  const { piece, start, remove, groups } = patch
  if (
    revision === undefined ||
    patch.baseRevision !== revision ||
    ![piece, start, remove].every((n) => Number.isSafeInteger(n) && n >= 0) ||
    piece >= pages.length ||
    start + remove > pages[piece].groups.length ||
    !Array.isArray(groups)
  )
    return
  const page = pages[piece]
  const next = pages.slice()
  next[piece] = {
    ...page,
    groups: [...page.groups.slice(0, start), ...groups, ...page.groups.slice(start + remove)],
  }
  return next
}
