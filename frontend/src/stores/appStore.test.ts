import { beforeEach, describe, expect, it, vi } from 'vitest'

const getDashboardStats = vi.fn()
const getSessionHistory = vi.fn()
const getBuyIns = vi.fn()

vi.mock('@/services/ipcService', () => ({
  ipcService: {
    getDashboardStats: (...args: unknown[]) => getDashboardStats(...args),
    getSessionHistory: (...args: unknown[]) => getSessionHistory(...args),
    getBuyIns: (...args: unknown[]) => getBuyIns(...args),
  },
}))

import { useAppStore } from './appStore'
import { useFilterStore } from './filterStore'

/** A promise settled by hand, to control the order in which backend answers arrive. */
function deferred<T>() {
  let resolve!: (value: T) => void
  const promise = new Promise<T>((res) => {
    resolve = res
  })
  return { promise, resolve }
}

describe('appStore refresh', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useFilterStore.setState({ heroName: 'hero' })
    getBuyIns.mockResolvedValue({ success: true, data: [] })
    getDashboardStats.mockResolvedValue({ success: true, data: {} })
    getSessionHistory.mockResolvedValue({ success: true, data: [] })
  })

  it('applies the table bucket to dashboard and session requests until reset', async () => {
    const filters = useFilterStore.getState()
    expect(filters.simultaneousTables).toBeNull()
    filters.setSimultaneousTables(6)
    await useAppStore.getState().refreshAll()
    expect(getDashboardStats.mock.calls[0].at(-1)).toBe(6)
    expect(getSessionHistory.mock.calls[0].at(-1)).toBe(6)
    filters.resetFilters()
    expect(useFilterStore.getState().simultaneousTables).toBeNull()
  })

  it('passes multiple table counts through both shared requests and clears them with all', async () => {
    useFilterStore.getState().setSimultaneousTables([1, 3])
    await useAppStore.getState().refreshAll()
    expect(getDashboardStats.mock.calls[0].at(-1)).toEqual([1, 3])
    expect(getSessionHistory.mock.calls[0].at(-1)).toEqual([1, 3])
    useFilterStore.getState().setSimultaneousTables(null)
    await useAppStore.getState().refreshAll()
    expect(getDashboardStats.mock.calls.at(-1)?.at(-1)).toBeNull()
  })

  it('sends the selected buy-ins to dashboard and session requests', async () => {
    useFilterStore.getState().setBuyIn([0.2, 5])
    await useAppStore.getState().refreshAll()
    expect(getDashboardStats.mock.calls[0].at(-2)).toEqual([0.2, 5])
    expect(getSessionHistory.mock.calls[0].at(-2)).toEqual([0.2, 5])
    useFilterStore.getState().resetFilters()
    expect(useFilterStore.getState().buyIn).toBe('all')
  })

  it('clears combined results when the last hero is deselected during a refresh', async () => {
    const stale = deferred<{ success: boolean; data: { total_hands: number } }>()
    getDashboardStats.mockReturnValueOnce(stale.promise)
    const older = useAppStore.getState().refreshAll()
    useFilterStore.setState({ heroName: null })
    await useAppStore.getState().refreshAll()
    stale.resolve({ success: true, data: { total_hands: 5 } })
    await older
    expect(useAppStore.getState()).toMatchObject({ dashboardStats: null, sessions: [], isLoading: false })
  })

  it('keeps loading until the latest of two overlapping refreshes completes', async () => {
    const first = deferred<{ success: boolean; data: unknown[] }>()
    getSessionHistory.mockReturnValueOnce(first.promise)

    const older = useAppStore.getState().refreshAll()
    const newer = useAppStore.getState().refreshAll()

    await newer
    expect(useAppStore.getState().isLoading).toBe(false)

    // The older refresh finishing last must neither end nor restart the loading state.
    first.resolve({ success: true, data: [] })
    await older
    expect(useAppStore.getState().isLoading).toBe(false)
  })

  it('does not hide the loading state when an older refresh finishes first', async () => {
    const slow = deferred<{ success: boolean; data: unknown[] }>()
    getSessionHistory.mockReturnValueOnce(Promise.resolve({ success: true, data: [] })).mockReturnValueOnce(slow.promise)

    const older = useAppStore.getState().refreshAll()
    const newer = useAppStore.getState().refreshAll()

    await older
    expect(useAppStore.getState().isLoading).toBe(true)

    slow.resolve({ success: true, data: [] })
    await newer
    expect(useAppStore.getState().isLoading).toBe(false)
  })

  it('ignores the answer of a superseded sessions request', async () => {
    const stale = deferred<{ success: boolean; data: unknown[] }>()
    getSessionHistory.mockReturnValueOnce(stale.promise).mockResolvedValueOnce({ success: true, data: [{ session_date: 'new' }] })

    const older = useAppStore.getState().loadSessions()
    await useAppStore.getState().loadSessions()
    stale.resolve({ success: true, data: [{ session_date: 'old' }] })
    await older

    expect(useAppStore.getState().sessions).toEqual([{ session_date: 'new' }])
  })
})
