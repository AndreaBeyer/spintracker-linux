import type { ArchiveProgress, ArchiveResult } from '@/services/archiveResult'
import { create } from 'zustand'
import { ipcService, type AutoImportFolder, type AutoImportStatus } from '@/services/ipcService'
import { useAppStore } from './appStore'

/** Hands arrive in bursts while playing: reload the data once the burst is over. */
const REFRESH_DEBOUNCE_MS = 2000

const INITIAL_STATUS: AutoImportStatus = { state: 'starting', message: null }

let loadRequest = 0
let statusRevision = 0

interface AutoImportState {
  enabled: boolean
  folders: AutoImportFolder[]
  detected: AutoImportFolder[]
  status: AutoImportStatus
  archiveFolder: string
  archiveAuto: boolean
  archiveTrashOriginals: boolean
  archiveTrashAvailable: boolean
  archiveProgress: ArchiveProgress | null
  archiveResult: ArchiveResult | null
  archiveSync: boolean
  cleanNow: () => Promise<void>
  syncNow: () => Promise<void>
  dismissArchive: () => void
  loaded: boolean
  load: () => Promise<void>
  save: (enabled: boolean, folders: AutoImportFolder[], archiveFolder?: string, archiveAuto?: boolean, archiveTrashOriginals?: boolean) => Promise<string | null>
  /** Subscribes to the backend events; returns the cleanup function. */
  listen: () => () => void
}

export const useAutoImportStore = create<AutoImportState>((set, get) => ({
  enabled: false,
  folders: [],
  detected: [],
  status: INITIAL_STATUS,
  loaded: false,
  archiveFolder: '',
  archiveAuto: false,
  archiveTrashOriginals: false,
  archiveTrashAvailable: false,
  archiveProgress: null,
  archiveResult: null,
  archiveSync: false,
  dismissArchive: () => set({ archiveResult: null }),
  cleanNow: async () => {
    if (get().archiveProgress) return
    set({ archiveProgress: { current: 0, total: 0, file: '' }, archiveResult: null, archiveSync: false })
    const archiveResult = await ipcService.archiveBetclicNow()
    set({ archiveResult, archiveProgress: null })
  },

  syncNow: async () => {
    if (get().archiveProgress) return
    set({ archiveProgress: { current: 0, total: 0, file: '' }, archiveResult: null, archiveSync: true })
    const archiveResult = await ipcService.syncBetclicArchives()
    set({ archiveResult, archiveProgress: null })
  },

  load: async () => {
    const request = ++loadRequest
    const revision = statusRevision
    const result = await ipcService.getAutoImport()
    if (!result.success || request !== loadRequest) return
    set({
      enabled: result.enabled,
      folders: result.folders,
      detected: result.detected,
      // A newer event must win over the status in an in-flight reply.
      ...(revision === statusRevision ? { status: result.status } : {}),
      archiveFolder: result.archiveFolder ?? '',
      archiveAuto: result.archiveAuto ?? false,
      archiveTrashOriginals: result.archiveTrashOriginals ?? false,
      archiveTrashAvailable: result.archiveTrashAvailable ?? false,
      loaded: true,
    })
  },

  save: async (enabled, folders, archiveFolder = get().archiveFolder, archiveAuto = get().archiveAuto, archiveTrashOriginals = get().archiveTrashOriginals) => {
    const result = await ipcService.setAutoImport(enabled, folders, archiveFolder, archiveAuto, archiveTrashOriginals)
    if (!result.success) return result.error ?? 'unavailable'
    set({ enabled, folders, archiveFolder, archiveAuto, archiveTrashOriginals })
    return null
  },

  listen: () => {
    let refreshTimer: ReturnType<typeof setTimeout> | null = null
    const stopProgress = ipcService.onArchiveProgress(archiveProgress => set({ archiveProgress, archiveResult: null }))
    const stopFinished = ipcService.onArchiveFinished(archiveResult => set({ archiveResult, archiveProgress: null, archiveSync: false }))
    // After registration, the snapshot and live events cover both sides of startup.
    const stopStatus = ipcService.onAutoImportStatus((status) => {
      statusRevision++
      set({ status })
    }, () => void get().load())
    const stopHands = ipcService.onHandsImported(() => {
      if (refreshTimer) clearTimeout(refreshTimer)
      refreshTimer = setTimeout(() => void useAppStore.getState().refreshAll(), REFRESH_DEBOUNCE_MS)
    })
    return () => {
      stopProgress()
      stopFinished()
      stopStatus()
      stopHands()
      if (refreshTimer) clearTimeout(refreshTimer)
    }
  },
}))
