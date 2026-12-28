// Tudo o que o Notker lembra entre uma sessão e outra. As partituras ficam fora disso.
import { invoke } from '@tauri-apps/api/core'

/** Todas as chaves do app começam assim: preferências, estilos, atalhos, tour e recuperação. */
const prefix = 'notker.'
export function clearStorage(storage: Storage) {
  const keys = Array.from({ length: storage.length }, (_, i) => storage.key(i))
  for (const key of keys) if (key?.startsWith(prefix)) storage.removeItem(key)
}
/** Volta ao estado da primeira abertura. A janela recarrega em seguida. */
export async function resetMemory(chants: boolean) {
  await invoke('reset_memory', { chants })
  // Sem pausa entre apagar e recarregar, para nada ser gravado de novo.
  clearStorage(localStorage)
  location.reload()
}
