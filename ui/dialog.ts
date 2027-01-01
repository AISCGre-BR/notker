import type { Directive } from 'vue'

// Comportamento comum dos diálogos modais: o foco entra, fica e volta. Com o
// diálogo focável, um clique no seu interior não leva o foco para a página, e o
// Esc tratado por cada janela continua funcionando.
const focusable = 'button, [href], input, select, textarea, summary, [tabindex]:not([tabindex="-1"])'
const stops = new WeakMap<HTMLElement, () => void>()

export const vDialog: Directive<HTMLElement> = {
  mounted(dialog) {
    // Nos testes, o DOM é simulado e não tem foco.
    if (typeof document === 'undefined' || typeof dialog.hasAttribute !== 'function') return
    const opener = document.activeElement as HTMLElement | null
    if (!dialog.hasAttribute('tabindex')) dialog.setAttribute('tabindex', '-1')
    const trap = (event: KeyboardEvent) => {
      if (event.key !== 'Tab') return
      const items = [...dialog.querySelectorAll<HTMLElement>(focusable)].filter(
        (item) => !item.matches(':disabled') && item.getClientRects().length,
      )
      const edge = event.shiftKey ? items[0] : items.at(-1)
      const active = document.activeElement
      if (!items.length || (active !== edge && active !== dialog)) return
      event.preventDefault()
      ;(event.shiftKey ? items.at(-1) : items[0])!.focus()
    }
    dialog.addEventListener('keydown', trap)
    // Cada janela escolhe o próprio campo inicial; sem escolha, o diálogo.
    const timer = setTimeout(() => {
      if (!dialog.contains(document.activeElement)) dialog.focus()
    })
    stops.set(dialog, () => {
      clearTimeout(timer)
      dialog.removeEventListener('keydown', trap)
      // Só volta a um campo de texto ou a outro diálogo: um botão focado
      // repetiria o comando com Espaço ou Enter.
      if (opener?.isConnected && opener.matches('input, textarea, [contenteditable], [role="dialog"], [role="dialog"] *'))
        setTimeout(() => opener.focus())
    })
  },
  beforeUnmount(dialog) {
    stops.get(dialog)?.()
  },
}
