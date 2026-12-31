import { invoke } from '@tauri-apps/api/core'
import type { Score } from './model'
import { readPreferences } from './preferences'

/** Uma peça exportada: pelo índice no documento aberto ou, se veio de outro arquivo, pelo texto. */
export type Piece = { title: string; index?: number; text?: string }

/** Grava a exportação. O Rust acrescenta os metadados e pergunta o destino. */
export function saveExport(name: string, extension: string, data: string, pieces: Piece[]) {
  const { author, includeAuthor, embedSource } = readPreferences()
  return invoke<string | null>('export_score', {
    name,
    extension,
    data,
    origin: { author: includeAuthor ? author : '', embedSource, pieces },
  })
}

/** Uma peça anexada só à impressão, com o GABC de onde veio. */
export type Attached = { page: Score; source: string }
