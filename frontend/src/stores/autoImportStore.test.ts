import { beforeEach, describe, expect, it, vi } from 'vitest'

import type { AutoImportStatus } from '@/services/ipcService'
import { useAutoImportStore } from './autoImportStore'

const ipc = vi.hoisted(() => ({
  getAutoImport: vi.fn(),
  syncBetclicArchives: vi.fn(),
  archiveBetclicNow: vi.fn(),
  onAutoImportStatus: vi.fn(),
  onArchiveProgress: vi.fn(() => () => {}),
  onArchiveFinished: vi.fn(() => () => {}),
  onHandsImported: vi.fn(() => () => {}),
}))

vi.mock('@/services/ipcService', () => ({ ipcService: ipc }))

const off: AutoImportStatus = { state: 'off', message: null }
const watching: AutoImportStatus = { state: 'watching', message: null }

const snapshot = (status: AutoImportStatus) => ({
  success: true,
  enabled: true,
  folders: [],
  detected: [],
  status,
})

describe('auto-import startup', () => {
  let onStatus: (status: AutoImportStatus) => void
  let onAttached: () => void

  beforeEach(() => {
    vi.clearAllMocks()
    useAutoImportStore.setState({ status: off, enabled: false, loaded: false })
    ipc.getAutoImport.mockResolvedValue(snapshot(watching))
    ipc.onAutoImportStatus.mockImplementation((status, attached) => {
      onStatus = status
      onAttached = attached
      return () => {}
    })
  })

  it('only reads the first snapshot once the native status listener is attached', async () => {
    const stop = useAutoImportStore.getState().listen()
    try {
      expect(ipc.getAutoImport).not.toHaveBeenCalled()
      onAttached()
      await vi.waitFor(() => expect(useAutoImportStore.getState().status).toEqual(watching))
    } finally {
      stop()
    }
  })

  it('does not replace a live status with a stale snapshot', async () => {
    let finish!: (value: ReturnType<typeof snapshot>) => void
    ipc.getAutoImport.mockReturnValueOnce(new Promise(resolve => { finish = resolve }))
    const stop = useAutoImportStore.getState().listen()
    try {
      onAttached()
      onStatus(watching)
      finish(snapshot(off))
      await vi.waitFor(() => expect(useAutoImportStore.getState().loaded).toBe(true))
      expect(useAutoImportStore.getState()).toMatchObject({ status: watching, enabled: true })
    } finally {
      stop()
    }
  })

  it('does not display another database’s status when a newer read already completed', async () => {
    let finish!: (value: ReturnType<typeof snapshot>) => void
    ipc.getAutoImport.mockReturnValueOnce(new Promise(resolve => { finish = resolve }))
    const old = useAutoImportStore.getState().load()
    await useAutoImportStore.getState().load()
    finish({ ...snapshot(off), enabled: false })
    await old
    expect(useAutoImportStore.getState()).toMatchObject({ status: watching, enabled: true })
  })
})


describe('Betclic archive synchronization', () => {
  it('runs only the synchronization command and blocks another job until it finishes', async () => {
    useAutoImportStore.setState({ archiveProgress: null, archiveResult: null, archiveSync: false })
    ipc.syncBetclicArchives.mockClear()
    ipc.archiveBetclicNow.mockClear()
    const result = { report: { days: ['2026-01-03'], archived: 0, renamed: 0, trashed: 0, imported: 2, duplicates: 0, alreadyImported: 1, issues: [] } }
    let finish!: (value: typeof result) => void
    ipc.syncBetclicArchives.mockReturnValueOnce(new Promise(resolve => { finish = resolve }))
    const running = useAutoImportStore.getState().syncNow()
    expect(useAutoImportStore.getState().archiveSync).toBe(true)
    expect(useAutoImportStore.getState().archiveProgress).not.toBeNull()
    await useAutoImportStore.getState().cleanNow()
    await useAutoImportStore.getState().syncNow()
    expect(ipc.syncBetclicArchives).toHaveBeenCalledTimes(1)
    expect(ipc.archiveBetclicNow).not.toHaveBeenCalled()
    finish(result)
    await running
    expect(useAutoImportStore.getState()).toMatchObject({ archiveSync: true, archiveProgress: null, archiveResult: result })
  })
})
