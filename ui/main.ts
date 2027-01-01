import { createApp, watch } from 'vue'
import { invoke } from './timing'
import { language } from './i18n'
import App from './App.vue'
import { recordError } from './errors'
import './style.css'

import { fontPath, musicFonts, textFonts } from './fonts'
import { restoreSystemFonts } from './systemFonts'
import { applyTheme, readTheme } from './theme'

if ('__TAURI_INTERNALS__' in window) {
  watch(language, (id) => void invoke('set_language', { language: id }), { immediate: true })
}
applyTheme(readTheme())
window.addEventListener('error', (event) => recordError('tela', event.error ?? event.message))
window.addEventListener('unhandledrejection', (event) => recordError('tela', event.reason))

const files = import.meta.glob<string>('./fonts/*.{otf,ttf}', {
  eager: true,
  import: 'default',
  query: '?url',
})
async function register(name: string) {
  const face = new FontFace(name, 'url(' + files[fontPath(name)] + ')')
  document.fonts.add(face)
  if (textFonts.includes(name)) await face.load()
}
Promise.allSettled([
  ...[...textFonts, ...musicFonts, 'gregall', 'grelaon'].map(register),
  restoreSystemFonts(),
]).then(() => {
  const app = createApp(App)
  app.config.errorHandler = (error, _, info) => {
    recordError('tela: ' + info, error)
    console.error(error)
  }
  app.mount('#app')
})
