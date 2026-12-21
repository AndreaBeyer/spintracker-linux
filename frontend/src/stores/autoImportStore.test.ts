import { beforeEach, describe, expect, it, vi } from 'vitest'

import type { AutoImportStatus } from '@/services/ipcService'
import { useAutoImportStore } from './autoImportStore'

const ipc = vi.hoisted(() => ({
  getAutoImport: vi.fn(),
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
