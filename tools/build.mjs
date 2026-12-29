// Compila a interface. A checagem de tipos e o Vite não dependem um do outro e rodam ao mesmo tempo.
import { spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('..', import.meta.url))
// O cache fica em node_modules para que `npm ci` o descarte junto com as versões antigas.
const cache = 'node_modules/.cache/vue-tsc.tsbuildinfo'
const steps = [
  ['vue-tsc/bin/vue-tsc.js', '--noEmit', '--incremental', '--tsBuildInfoFile', cache],
  ['vite/bin/vite.js', 'build'],
]
const run = ([script, ...args]) =>
  new Promise((done) =>
    spawn(process.execPath, ['node_modules/' + script, ...args], { cwd: root, stdio: 'inherit' })
      .on('error', (error) => {
        console.error(error)
        done(false)
      })
      .on('close', (code) => {
        if (code !== 0) console.error(`Falha em ${script}.`)
        done(code === 0)
      }),
  )
// Espere as duas: assim os erros de ambas aparecem de uma vez.
const results = await Promise.all(steps.map(run))
process.exitCode = results.every(Boolean) ? 0 : 1
