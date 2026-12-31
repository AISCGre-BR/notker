import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, writeFileSync, openSync, closeSync } from 'node:fs'
import { build } from 'vite'
import { h } from 'vue'
import { renderToString } from 'vue/server-renderer'

export async function prepare(dir, files) {
  mkdirSync(dir, { recursive: true })
  const run = (command, args, input) => {
    let fd
    if (input !== undefined) {
      const file = dir + '/input.txt'
      writeFileSync(file, input)
      fd = openSync(file, 'r')
    }
    try {
      return execFileSync(command, args, {
        stdio: [fd ?? 'ignore', 'pipe', 'inherit'],
        encoding: 'utf8',
        maxBuffer: 20_000_000,
      })
    } finally {
      if (fd !== undefined) closeSync(fd)
    }
  }
  const scores = run('cargo', [
    'run',
    '-q',
    '--locked',
    '--offline',
    '-p',
    'notker-desktop',
    '--example',
    'visual',
    '--',
    ...files,
  ])
    .trim()
    .split('\n')
    .map((line) => JSON.parse(line))
  await build({
    logLevel: 'error',
    build: {
      outDir: dir + '/bundle',
      lib: { entry: 'tests/print.ts', formats: ['es'], fileName: () => 'print.mjs' },
      rollupOptions: { external: ['vue'] },
    },
  })
  const widths = JSON.parse(
    run(
      'python3',
      [
        '-c',
        `
from PIL import ImageFont
import json, sys
font=ImageFont.truetype("ui/fonts/lmroman10-regular.otf",1000)
print(json.dumps({c:font.getlength(c) for c in set(sys.stdin.read())}))
`,
      ],
      JSON.stringify(scores) + '℣℟Ⱥœ́ǽ†∗ ·-',
    ),
  )
  const measureText = (text) => ({
    width: Array.from(text).reduce((a, c) => a + (widths[c] ?? 500), 0),
  })
  globalThis.document = { createElement: () => ({ getContext: () => ({ measureText }) }) }
  const api = await import('../' + dir + '/bundle/print.mjs')
  const { PrintPage, drawing } = api
  async function render(page, engraving, marks) {
    const svg = (await renderToString(h(PrintPage, { page, engraving, marks }))).replace(
      / data-v-[a-f0-9]+(?=[ >])/g,
      '',
    )
    assert.doesNotMatch(svg, /NaN|Infinity|<rect|class="hit|clef-hit|break-marker/)
    return parse(svg)
  }
  // Reconstrua a parte do DOM utilizada pelo exportador com o SVG real.
  function parse(svg) {
    const dom = JSON.parse(
      run(
        'python3',
        [
          '-c',
          `
import xml.etree.ElementTree as ET, sys, json
def node(e):
    content=[]
    def text(t):
        if t: content.append(dict(nodeType=3,textContent=t))
    text(e.text)
    for child in e:
        content.append(node(child))
        text(child.tail)
    return dict(nodeType=1,localName=e.tag.split('}')[-1],attributes=[dict(name=k,value=v) for k,v in e.items()],childNodes=content)
print(json.dumps(node(ET.fromstring(sys.stdin.read()))))
`,
        ],
        svg,
      ),
    )
    return drawing(dom)
  }

  return { ...api, scores, render, parse, run }
}
