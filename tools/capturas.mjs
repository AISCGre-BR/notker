// Refaz as imagens de docs/tutorial com o app de verdade. Só no Linux, em uma sessão
// gráfica: uma janela do Notker aparece por alguns segundos. Requer WebKitWebDriver
// (no Fedora, pacote webkitgtk6.0; no Ubuntu, webkit2gtk-driver) e `cargo build --release`.
// Os dados e as preferências de quem executa não são usados nem alterados.
import { spawn } from 'node:child_process'
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { setTimeout as wait } from 'node:timers/promises'

const output = resolve(process.argv[2] ?? 'docs/tutorial')
const binary = resolve('target/release/notker-desktop')
const home = mkdtempSync(join(tmpdir(), 'notker-capturas-'))
const chant = join(home, 'Cantos', 'Ave maris stella.gabc')
mkdirSync(join(home, 'Cantos'))
mkdirSync(output, { recursive: true })
copyFileSync('ui/ave-maris-stella.gabc', chant)

const port = 4490
// A sessão D-Bus própria evita entregar o arquivo a um Notker já aberto.
const driver = spawn('dbus-run-session', ['--', 'WebKitWebDriver', '--port=' + port], {
  stdio: 'ignore',
  detached: true,
  env: {
    ...process.env,
    TAURI_AUTOMATION: 'true',
    TAURI_WEBVIEW_AUTOMATION: 'true',
    XDG_DATA_HOME: join(home, 'data'),
    XDG_CONFIG_HOME: join(home, 'config'),
    XDG_CACHE_HOME: join(home, 'cache'),
  },
})
async function call(method, path, body) {
  const response = await fetch(`http://127.0.0.1:${port}/session${path}`, {
    method,
    headers: { 'Content-Type': 'application/json' },
    body: body && JSON.stringify(body),
    signal: AbortSignal.timeout(20_000),
  })
  const { value } = await response.json()
  if (!response.ok) throw new Error(`${value.error}: ${value.message}`)
  return value
}
let session
const run = (script, ...args) => call('POST', session + '/execute/sync', { script, args })
async function until(script, ...args) {
  for (let i = 0; i < 50; i++) {
    if (await run(script, ...args)) return
    await wait(100)
  }
  throw new Error('Não apareceu a tempo: ' + JSON.stringify(args))
}
/** Clica no botão visível com este nome. Falha se ele não existir mais. */
const click = (name) =>
  until(
    `const b = [...document.querySelectorAll('button')].find((b) => {
       const label = b.querySelector('.sc-menu__check + span') ?? b
       return !b.disabled && b.offsetParent && [label.textContent.trim(), b.ariaLabel].includes(arguments[0])
     })
     b?.click()
     return !!b`,
    name,
  )
async function shot(name) {
  await wait(400)
  const png = await call('GET', session + '/screenshot')
  writeFileSync(join(output, name + '.png'), Buffer.from(png, 'base64'))
  console.log(name + '.png')
}

try {
  for (let i = 0; ; i++) {
    try {
      const value = await call('POST', '', {
        capabilities: {
          alwaysMatch: { 'webkitgtk:browserOptions': { binary, args: [chant] } },
        },
      })
      session = '/' + value.sessionId
      break
    } catch (error) {
      if (i > 20 || !(error instanceof TypeError)) throw error
      await wait(200)
    }
  }
  await until(`return !!document.querySelector('.sheet')`)
  await click('Editar')
  await click('Configurações…')
  await click('Pergaminho')
  await click('Fechar')
  await run('return document.fonts.ready.then(() => true)')
  await shot('tela')
  await click('Arquivo')
  await shot('menu-arquivo')
  await click('Arquivo')
  await click('Exibir')
  await click('Aparência…')
  await shot('aparencia')
  await click('Paletas')
  await click('Buscar ações')
  await run(
    `const i = document.querySelector('.sc-backdrop input')
     i.value = 'silaba'
     i.dispatchEvent(new Event('input', { bubbles: true }))`,
  )
  await shot('busca-acoes')
} finally {
  if (session) await call('DELETE', session).catch(() => {})
  try {
    process.kill(-driver.pid)
  } catch {
    /* já terminou */
  }
  rmSync(home, { recursive: true, force: true })
}
