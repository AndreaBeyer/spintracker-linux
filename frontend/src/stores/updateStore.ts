import { create } from 'zustand'
import { ipcService } from '@/services/ipcService'

interface UpdateState {
  isAvailable: boolean
  isChecking: boolean
  isDownloading: boolean
  isDownloaded: boolean
  isInstalling: boolean
  isOpen: boolean
  upToDate: boolean
  version: string
  releaseNotes: string
  progress: number
  error: 'check' | 'releases' | 'download' | 'install' | null
  initialize: () => () => void
  setOpen: (open: boolean) => void
  downloadUpdate: () => Promise<void>
  quitAndInstall: () => Promise<void>
}

const idle = {
  isAvailable: false,
  isChecking: false,
  isDownloading: false,
  isDownloaded: false,
  isInstalling: false,
  isOpen: false,
  upToDate: false,
  version: '',
  releaseNotes: '',
  progress: 0,
  error: null,
}

export const useUpdateStore = create<UpdateState>((set) => ({
  ...idle,
  setOpen: (isOpen) => set({ isOpen }),
  initialize: () =>
    ipcService.onUpdateStatus(({ status, version, releaseNotes, progress, error }) => {
      switch (status) {
        case 'checking':
          set({ isChecking: true, upToDate: false, error: null })
          break
        case 'available':
          set({ ...idle, isOpen: true, isAvailable: true, version: version ?? '', releaseNotes: releaseNotes ?? '' })
          break
        case 'not-available':
          set({ ...idle, upToDate: true })
          break
        case 'downloading':
          set({ isDownloading: true, progress: progress?.percent ?? 0 })
          break
        case 'downloaded':
          set({ isDownloading: false, isDownloaded: true, version: version ?? '', progress: 100 })
          break
        case 'error':
          set({
            isChecking: false, isDownloading: false, isInstalling: false,
            error: error === 'download' || error === 'install' || error === 'releases' ? error : 'check',
          })
          break
      }
    }),

  downloadUpdate: async () => {
    set({ error: null, progress: 0 })
    await ipcService.downloadUpdate()
  },

  quitAndInstall: async () => {
    set({ error: null, isInstalling: true })
    const result = await ipcService.quitAndInstall()
    if (result?.success === false) set({ error: 'install', isInstalling: false })
  },
}))
