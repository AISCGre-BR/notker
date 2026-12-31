// Confere se o tutorial e o manual citam menus, controles e atalhos que existem.
// Convenção dos textos: **negrito** é um nome da interface e `Ctrl+X` é um atalho.
// Para dar ênfase, use *itálico*. Um negrito terminado em ponto ou dois-pontos é um rótulo.
import assert from 'node:assert/strict'
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parse } from 'vue/compiler-sfc'
import { build } from 'vite'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'

// O README e o tutorial compartilham a captura gerada por npm run docs:imagens.
assert.match(readFileSync('README.md', 'utf8'), /!\[[^\]]*\]\(docs\/tutorial\/tela\.png\)/)
assert.match(readFileSync('docs/tutorial.md', 'utf8'), /!\[[^\]]*\]\(tutorial\/tela\.png\)/)

const files = ['docs/tutorial.md', 'docs/manual.md']
const dir = resolve('target/docs')
const clean = (text) => text.replace(/\s+/g, ' ').replace(/…\W*$/, '').trim()

// 1. Os menus vêm do app montado, com os atalhos padrão. Uma barra de menus de
//    mentira guarda a lista que a verdadeira receberia.
await build({
  logLevel: 'error',
  plugins: [
    {
      name: 'captura-menus',
      enforce: 'pre',
      resolveId: (id) => (id.endsWith('/MenuBar.vue') ? '\0menus' : undefined),
      load: (id) =>
        id === '\0menus'
          ? `export default { props: ['menus'], setup(p) { globalThis.menus = p.menus; return () => null } }`
          : undefined,
    },
  ],
  build: {
    outDir: dir,
    ssr: 'ui/App.vue',
    rollupOptions: { output: { entryFileNames: 'app.mjs' } },
  },
})
globalThis.document = {
  createElement: () => ({ getContext: () => ({ measureText: (t) => ({ width: t.length * 500 }) }) }),
}
globalThis.window = { __TAURI_INTERNALS__: { invoke: async () => null, transformCallback: () => 1, metadata: { currentWindow: { label: 'main' } } } }
const { default: App } = await import(pathToFileURL(dir + '/app.mjs').href)
await renderToString(createSSRApp(App))
// IDs não dependem do idioma nem de rótulos dinâmicos.
const registered = globalThis.menus.flatMap(menu => menu.actions)
assert(registered.every(action => typeof action.id === 'string' && action.id.length))
assert.equal(new Set(registered.map(action => action.id)).size, registered.length)
// Ações que só a busca mostra não contam como itens de menu.
const menus = globalThis.menus?.map((menu) => ({
  ...menu,
  actions: menu.actions.filter((action) => !action.searchOnly),
}))
assert(menus?.length, 'Os menus do app não foram encontrados.')
const shortcuts = new Set(menus.flatMap((m) => m.actions.map((a) => a.shortcut)).filter(Boolean))
// Teclas tratadas fora dos menus. Confira aqui ao mudar o teclado do editor.
for (const key of [
  'Alt+Shift+F', 'Esc', 'Enter', 'Shift', 'Ctrl', '←', '→', 'F2', 'Ctrl+Enter', 'Ctrl+Espaço', 'Ctrl+F', 'Ctrl+H',
  'Ctrl+Y', 'Ctrl+←/→', 'Shift+←/→', 'Shift+F10',
])
  shortcuts.add(key)

// 2. Os demais nomes saem do código dos componentes: textos, títulos e literais.
const names = new Set()
const add = (text) => names.add(clean(text))
function template(node) {
  if (node.type === 2) add(node.content)
  for (const prop of node.props ?? []) {
    if (prop.type === 6 && prop.value) add(prop.value.content)
    if (prop.type === 7 && prop.exp) literals(prop.exp.content)
  }
  if (node.type === 5) literals(node.content.content)
  node.children?.forEach(template)
}
function literals(code) {
  for (const [, , text] of code.matchAll(/(['"`])((?:\\.|(?!\1)[^\\\n])*)\1/g)) {
    if (!/^[^a-z]/.test(text)) continue
    add(text)
    // 'Salvar (' + atalho + ')' aparece na tela como "Salvar".
    add(text.replace(/\s*\($/, '').replace(/ \(.*\)$/, ''))
  }
}
for (const file of readdirSync('ui').filter((f) => /\.(vue|ts)$/.test(f))) {
  const source = readFileSync('ui/' + file, 'utf8')
  if (file.endsWith('.ts')) literals(source)
  else {
    const { descriptor } = parse(source)
    if (descriptor.template) template(descriptor.template.ast)
    literals((descriptor.script?.content ?? '') + '\n' + (descriptor.scriptSetup?.content ?? ''))
  }
}
for (const menu of menus) {
  add(menu.label)
  for (const action of menu.actions) add(action.label)
}

const fold = (text) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
function distance(a, b) {
  let row = Array.from({ length: b.length + 1 }, (_, i) => i)
  for (let i = 1; i <= a.length; i++) {
    const next = [i]
    for (let j = 1; j <= b.length; j++)
      next[j] = Math.min(row[j] + 1, next[j - 1] + 1, row[j - 1] + (a[i - 1] !== b[j - 1]))
    row = next
  }
  return row[b.length]
}
function similar(text, options) {
  const ranked = [...options]
    .map((option) => [distance(fold(text), fold(option)), option])
    .sort((a, b) => a[0] - b[0])
  return ranked[0]?.[0] <= Math.max(3, text.length * 0.6) ? ` Parecido: "${ranked[0][1]}".` : ''
}

/** Devolve os problemas do texto, cada um com a linha. */
export function check(source, base = 'docs') {
  const problems = []
  // Blocos de código não descrevem a interface. Mantenha as linhas para a contagem.
  const text = source.replace(/^```[^]*?^```/gm, (block) => block.replace(/[^\n]/g, ' '))
  const report = (index, message) =>
    problems.push(text.slice(0, index).split('\n').length + ': ' + message)
  for (const match of text.matchAll(/\*\*([^*]+)\*\*(?:\s*\(`([^`]+)`\))?/g)) {
    const label = clean(match[1])
    if (/[.:]$/.test(label)) continue
    const path = label.split('→').map(clean)
    const menu = menus.find((m) => m.label === path[0])
    if (menu && path.length > 1) {
      const action = menu.actions.find((a) => clean(a.label) === path[1])
      const elsewhere = menus.find((m) => m.actions.some((a) => clean(a.label) === path[1]))
      if (!action)
        report(
          match.index,
          `"${label}" não existe.` +
            (elsewhere
              ? ` Agora está em "${elsewhere.label} → ${path[1]}".`
              : similar(path[1], menu.actions.map((a) => clean(a.label)))),
        )
      else if (match[2] && action.shortcut !== match[2])
        report(match.index, `"${label}" usa ${action.shortcut ?? 'nenhum atalho'}, não ${match[2]}.`)
    } else
      for (const part of path)
        if (!names.has(part))
          report(match.index, `"${part}" não aparece na interface.${similar(part, names)}`)
  }
  for (const match of text.matchAll(/`((?:Ctrl|Shift|Alt|Esc|Enter|Insert|Delete|Espaço|F\d+|[←→↑↓])[^`]*)`/g))
    if (!shortcuts.has(match[1])) report(match.index, `o atalho ${match[1]} não existe.`)
  for (const match of text.matchAll(/\]\(([^)#\s]*)(?:#([^)]+))?\)/g)) {
    if (/^\w+:/.test(match[1])) continue
    const target = match[1] ? resolve(base, match[1]) : undefined
    if (target && !existsSync(target)) {
      report(match.index, `o arquivo ${match[1]} não existe.`)
      continue
    }
    if (!match[2]) continue
    const page = target ? readFileSync(target, 'utf8') : source
    const anchors = [...page.matchAll(/^#+ (.+)$/gm)].map((h) =>
      h[1].toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').trim().replace(/\s/g, '-'),
    )
    if (!anchors.includes(match[2])) report(match.index, `a seção #${match[2]} não existe.`)
  }
  return problems
}

let failed = false
for (const file of files)
  for (const problem of check(readFileSync(file, 'utf8'), dirname(file))) {
    failed = true
    console.error(file + ':' + problem)
  }
// Os guias de retomada não usam negrito para nomes da interface.
// Verifique seus caminhos e os scripts npm sem aplicar a gramática do manual.
const scripts = JSON.parse(readFileSync('package.json', 'utf8')).scripts
for (const file of ['AGENTS.md', 'docs/continuidade.md']) {
  const source = readFileSync(file, 'utf8')
  for (const [, path] of source.matchAll(/\]\(([^)#\s]+)(?:#[^)]+)?\)/g)) {
    if (/^\w+:/.test(path)) continue
    if (!existsSync(resolve(dirname(file), path))) {
      failed = true
      console.error(file + ': caminho inexistente: ' + path)
    }
  }
  for (const [, script] of source.matchAll(/npm run ([\w:-]+)/g)) {
    if (!Object.hasOwn(scripts, script)) {
      failed = true
      console.error(file + ': script npm inexistente: ' + script)
    }
  }
}
if (failed) {
  console.error('\nAtualize o texto, ou a interface, e confira se as imagens ainda valem.')
  process.exit(1)
}
console.log('Tutorial e manual citam só menus, controles e atalhos existentes; guias de retomada apontam para caminhos e scripts válidos.')
