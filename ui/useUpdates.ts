import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch, type Ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export const downloadLabels = {
  windowsInstaller: 'Instalador Windows',
  windowsPortable: 'Windows portátil (ZIP)',
  macAppleSilicon: 'macOS Apple Silicon (DMG)',
  macIntel: 'macOS Intel (DMG)',
  linuxAppImage: 'Linux (AppImage)',
} as const
export type UpdatePackage = keyof typeof downloadLabels
export type AvailableUpdate = { version: string; notes: string; downloads: UpdatePackage[] }
export type UpdateCheck = { currentVersion: string; available: AvailableUpdate | null }

const interval = 2 * 60 * 60 * 1000

/** As consultas não participam do estado ocupado, histórico ou rascunho da música. */
export function useUpdates(automatic: Readonly<Ref<boolean>>) {
  const result = shallowRef<UpdateCheck>()
  const available = computed(() => result.value?.available ?? null)
  const checking = ref(false)
  const failed = ref(false)
  const openFailed = ref(false)
  const opening = ref(false)
  const dismissedVersion = ref('')
  const showBanner = computed(() => automatic.value && !!available.value && dismissedVersion.value !== available.value.version)
  let timer: ReturnType<typeof setTimeout> | undefined
  let mounted = false
  let disposed = false

  function schedule() {
    clearTimeout(timer)
    if (mounted && automatic.value && !checking.value)
      timer = setTimeout(() => { void check() }, interval)
  }

  async function check() {
    if (disposed || checking.value) return
    clearTimeout(timer)
    checking.value = true
    failed.value = false
    openFailed.value = false
    try {
      const next = await invoke<UpdateCheck>('check_updates')
      if (!next || typeof next.currentVersion !== 'string') throw new Error('invalid-update-check')
      if (!disposed) result.value = next
    } catch {
      // Uma falha automática não interrompe a edição. Se uma versão mais
      // recente já foi encontrada, mantemos o aviso e indicamos a falha ao abrir.
      if (!disposed) failed.value = true
    } finally {
      if (!disposed) {
        checking.value = false
        schedule()
      }
    }
  }

  async function open(packageId: UpdatePackage | null = null) {
    const update = available.value
    if (!update || opening.value || disposed || (packageId && !update.downloads.includes(packageId))) return
    opening.value = true
    openFailed.value = false
    try {
      await invoke('open_update_link', { version: update.version, package: packageId })
    } catch {
      if (!disposed) openFailed.value = true
    } finally {
      if (!disposed) opening.value = false
    }
  }

  function dismissBanner() {
    dismissedVersion.value = available.value?.version ?? ''
  }

  onMounted(() => {
    mounted = true
    if (automatic.value) void check()
  })
  watch(automatic, (enabled) => {
    if (mounted && enabled) void check()
    else clearTimeout(timer)
  })
  onBeforeUnmount(() => {
    disposed = true
    mounted = false
    clearTimeout(timer)
  })

  return { result, available, checking, failed, openFailed, opening, showBanner, check, open, dismissBanner }
}
