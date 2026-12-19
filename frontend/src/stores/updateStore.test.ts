import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { UpdateStatus } from '@/services/ipcService'
import { useUpdateStore } from './updateStore'

let emit: (event: UpdateStatus) => void
const download = vi.fn()
vi.mock('@/services/ipcService', () => ({
  ipcService: {
    onUpdateStatus: (listener: typeof emit) => {
      emit = listener
      return () => {}
    },
    downloadUpdate: () => download(),
    quitAndInstall: async () => ({ success: false }),
  },
}))

describe('update feedback', () => {
  const state = useUpdateStore.getState
  beforeEach(() => {
    useUpdateStore.setState(useUpdateStore.getInitialState())
    state().initialize()
    download.mockClear()
  })

  it('distinguishes a failed check from an up-to-date installation', () => {
    emit({ status: 'checking' })
    emit({ status: 'error', error: 'check' })
    expect(state()).toMatchObject({ error: 'check', isChecking: false, upToDate: false })
    emit({ status: 'checking' })
    expect(state().error).toBeNull()
    emit({ status: 'not-available' })
    expect(state()).toMatchObject({ upToDate: true, isOpen: false, isChecking: false })
  })

  it('reports the browser fallback until the next check', () => {
    emit({ status: 'checking' })
    emit({ status: 'error', error: 'releases' })
    expect(state()).toMatchObject({ error: 'releases', isChecking: false, upToDate: false })
    emit({ status: 'checking' })
    expect(state().error).toBeNull()
  })

  it('reopens a postponed update without starting the download', () => {
    emit({ status: 'available', version: '2.0.0' })
    state().setOpen(false)
    expect(state().isAvailable).toBe(true)
    state().setOpen(true)
    expect(state().isOpen).toBe(true)
    expect(download).not.toHaveBeenCalled()
  })

  it('allows another installation attempt after cancellation', async () => {
    emit({ status: 'available', version: '2.0.0' })
    await state().downloadUpdate()
    expect(download).toHaveBeenCalledOnce()
    emit({ status: 'downloading', progress: { percent: 45 } })
    expect(state().progress).toBe(45)
    emit({ status: 'downloaded', version: '2.0.0' })
    await state().quitAndInstall()
    expect(state()).toMatchObject({ isDownloaded: true, isInstalling: false, error: 'install' })
  })
})
