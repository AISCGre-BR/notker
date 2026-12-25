// Referências e offsets de byte compartilhados pelos dois tipos de PDF.
export class PdfWriter {
  private objects: Blob[] = []
  add(body: string) {
    this.objects.push(new Blob([body]))
    return this.objects.length + ' 0 R'
  }
  stream(data: Blob, extra = '') {
    this.objects.push(
      new Blob([`<< /Length ${data.size} ${extra} >>\nstream\n`, data, '\nendstream']),
    )
    return this.objects.length + ' 0 R'
  }
  finish(pages: string[]) {
    this.objects[1] = new Blob([
      `<< /Type /Pages /Kids [${pages.join(' ')}] /Count ${pages.length} >>`,
    ])
    const parts = [new Blob(['%PDF-1.7\n'])]
    const offsets = ['0000000000 65535 f \n']
    let size = parts[0].size
    for (const body of this.objects) {
      const obj = new Blob([`${offsets.length} 0 obj\n`, body, '\nendobj\n'])
      offsets.push(String(size).padStart(10, '0') + ' 00000 n \n')
      parts.push(obj)
      size += obj.size
    }
    return new Blob(
      [
        ...parts,
        `xref\n0 ${offsets.length}\n${offsets.join('')}trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${size}\n%%EOF\n`,
      ],
      { type: 'application/pdf' },
    )
  }
  // A árvore de páginas é preenchida quando o número de folhas é conhecido.
  constructor() {
    this.add('<< /Type /Catalog /Pages 2 0 R >>')
    this.add('')
  }
  page(width: string, height: string, resources: string, commands: string) {
    const content = this.stream(new Blob([commands]))
    return this.add(
      `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Resources << ${resources} >> /Contents ${content} >>`,
    )
  }
}

// Uma página contínua com largura A4. O fundo branco permite descartar o canal alfa.
export async function imagePdf({ width, height, data }: ImageData) {
  const rgb = new Uint8Array(width * height * 3)
  for (let i = 0, j = 0; i < data.length; i += 4) {
    rgb[j++] = data[i]
    rgb[j++] = data[i + 1]
    rgb[j++] = data[i + 2]
  }
  const stream = new Blob([rgb]).stream().pipeThrough(new CompressionStream('deflate'))
  const pixels = await new Response(stream).blob()
  const pageHeight = ((595 * height) / width).toFixed(2)
  const draw = `q 595 0 0 ${pageHeight} 0 0 cm /Score Do Q\n`
  const pdf = new PdfWriter()
  const image = pdf.stream(
    pixels,
    `/Type /XObject /Subtype /Image /Width ${width} /Height ${height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode`,
  )
  return pdf.finish([pdf.page('595', pageHeight, `/XObject << /Score ${image} >>`, draw)])
}
