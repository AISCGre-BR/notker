import { invoke } from '@tauri-apps/api/core'
import type { PDFDocumentProxy } from 'pdfjs-dist'

export type ReferenceSource = {
  file: File
  review?: { read: number; total: number; warnings: string[]; overlays: Record<number, string> }
}

export async function pickReference(): Promise<ReferenceSource | undefined> {
  const media = await invoke<{ name: string; mime: string } | null>('open_file', {
    referenceOnly: true,
  })
  if (!media) return
  const bytes = await invoke<ArrayBuffer>('take_reference')
  return { file: new File([bytes], media.name, { type: media.mime }) }
}

export async function loadPdf(file: File) {
  const lib = await import('pdfjs-dist/legacy/build/pdf.mjs')
  const worker = await import('pdfjs-dist/legacy/build/pdf.worker.min.mjs?url')
  lib.GlobalWorkerOptions.workerSrc = worker.default
  return lib.getDocument({ data: await file.arrayBuffer() }).promise
}

// Limita o custo de páginas longas sem deformar as pautas.
function fit(width: number, height: number, scale: number) {
  return Math.min(scale, 16384 / Math.max(width, height), Math.sqrt(12000000 / (width * height)))
}

export async function drawPage(
  pdf: PDFDocumentProxy,
  index: number,
  canvas: HTMLCanvasElement,
  forOmr = false,
) {
  const page = await pdf.getPage(index)
  const { width, height } = page.getViewport({ scale: 1 })
  const scale = fit(width, height, forOmr ? 2400 / width : 2)
  const viewport = page.getViewport({ scale })
  canvas.width = Math.ceil(viewport.width)
  canvas.height = Math.ceil(viewport.height)
  await page.render({ canvas, viewport }).promise
  page.cleanup()
}

async function png(canvas: HTMLCanvasElement) {
  const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'))
  if (!blob) throw new Error('Não foi possível converter a página em PNG.')
  return blob.arrayBuffer()
}

export function imageUrl(file: File): Promise<string> {
  // A política de segurança permite imagens em data:, mas não em blob:.
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onerror = () => reject(reader.error)
    reader.onload = () => resolve(String(reader.result))
    reader.readAsDataURL(file)
  })
}

async function imageBytes(file: File, canvas: HTMLCanvasElement) {
  if (file.type === 'image/png' || file.type === 'image/jpeg') return file.arrayBuffer()
  const image = new Image()
  image.src = await imageUrl(file)
  await image.decode()
  const { naturalWidth: width, naturalHeight: height } = image
  const scale = fit(width, height, file.type === 'image/svg+xml' ? 2400 / width : 1)
  canvas.width = Math.ceil(width * scale)
  canvas.height = Math.ceil(height * scale)
  canvas.getContext('2d')!.drawImage(image, 0, 0, canvas.width, canvas.height)
  return png(canvas)
}

type Reading = { gabc: string; overlay: string; warnings: string[] }

export async function transcribe(file: File, progress: (page: number, total: number) => boolean) {
  const pdf = file.type === 'application/pdf' ? await loadPdf(file) : undefined
  const total = pdf?.numPages ?? 1
  const pages: string[] = []
  const warnings: string[] = []
  const overlays: Record<number, string> = {}
  const canvas = document.createElement('canvas')
  try {
    for (let page = 1; page <= total; page++) {
      if (!progress(page, total)) break
      try {
        if (pdf) await drawPage(pdf, page, canvas, true)
        const bytes = pdf ? await png(canvas) : await imageBytes(file, canvas)
        const reading = await invoke<Reading>('recognize_page', bytes)
        // A página original mantém seu número mesmo quando a anterior falha.
        overlays[page] = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(reading.overlay)
        pages.push(reading.gabc)
        warnings.push(...reading.warnings.map((message) => `Pág. ${page} · ${message}`))
      } catch (error) {
        warnings.push(`Pág. ${page} · ${error}`)
      }
    }
  } finally {
    canvas.width = canvas.height = 0
    await pdf?.loadingTask.destroy()
  }
  return { pages, review: { read: pages.length, total, warnings, overlays } }
}
