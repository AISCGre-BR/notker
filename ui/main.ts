import { createApp } from 'vue'
import App from './App.vue'
import './style.css'

import { fontPath, musicFonts, textFonts } from './fonts'
import { restoreSystemFonts } from './systemFonts'
import { applyTheme, readTheme } from './theme'

applyTheme(readTheme())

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
]).then(() =>
  createApp(App).mount('#app'),
)
