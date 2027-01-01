// As fontes do sistema entram no mesmo registro das embutidas. Assim a medição,
// a tela, o SVG e o PDF usam os mesmos bytes, mesmo em outro computador.
import { invoke } from '@tauri-apps/api/core'
import { files, knownFont } from './fontData'
import { fontPath, fontRoles, loadedFonts } from './fonts'

export async function systemFonts() {
  const names = await invoke<string[]>('system_fonts')
  return names.filter((name) => loadedFonts.has(name) || !knownFont(name))
}

export async function loadSystemFont(name: string) {
  if (knownFont(name)) return
  const data = await invoke<string>('system_font', { name })
  const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0))
  const face = new FontFace(name, bytes)
  await face.load()
  document.fonts.add(face)
  files[fontPath(name)] = 'data:font/ttf;base64,' + data
  loadedFonts.add(name)
}

/** Carregue as fontes escolhidas na sessão anterior antes de medir a partitura. */
export async function restoreSystemFonts() {
  try {
    const saved = JSON.parse(localStorage.getItem('notker.engraving') ?? '{}')
    const names = new Set(fontRoles.map(([key]) => saved[key]).filter((n) => typeof n === 'string'))
    await Promise.allSettled([...names].map(loadSystemFont))
  } catch {
    // Sem preferências legíveis, valem as fontes embutidas.
  }
}
