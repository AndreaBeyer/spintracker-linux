import { describe, expect, it, vi } from 'vitest'
import { getDateRangeParams } from './filterStore'

const none = { customDateFrom: null, customDateTo: null, selectedSession: null }

describe('getDateRangeParams', () => {
  it('uses full local days for custom dates including previously saved times', () => {
    const { dateFrom, dateTo } = getDateRangeParams({ dateRange: 'custom', ...none, customDateFrom: '2026-05-25T14:30', customDateTo: '2026-05-26' })
    const asInstant = (utc: string | null) => new Date(`${utc?.replace(' ', 'T')}Z`).getTime()
    expect(asInstant(dateFrom)).toBe(new Date('2026-05-25T00:00').getTime())
    expect(asInstant(dateTo)).toBe(new Date('2026-05-26T23:59:59').getTime())
  })

  it('includes the entire selected day across a clock change', () => {
    const day = '2026-03-29'
    const { dateFrom, dateTo } = getDateRangeParams({ ...none, dateRange: 'custom', customDateFrom: day, customDateTo: day })
    expect(new Date(`${dateFrom?.replace(' ', 'T')}Z`)).toEqual(new Date(2026, 2, 29))
    expect(new Date(`${dateTo?.replace(' ', 'T')}Z`)).toEqual(new Date(2026, 2, 29, 23, 59, 59))
  })

  it('starts "today" at the local midnight, expressed in UTC', () => {
    const { dateFrom, dateTo } = getDateRangeParams({ dateRange: 'today', ...none })
    const midnight = new Date()
    midnight.setHours(0, 0, 0, 0)
    expect(new Date(`${dateFrom?.replace(' ', 'T')}Z`).getTime()).toBe(midnight.getTime())
    expect(dateTo).toBeNull()
  })

  it('covers the previous local day even when the clocks change', () => {
    vi.useFakeTimers()
    try {
      vi.setSystemTime(new Date(2026, 2, 30, 12))
      const { dateFrom, dateTo } = getDateRangeParams({ dateRange: 'yesterday', ...none })
      expect(new Date(`${dateFrom?.replace(' ', 'T')}Z`)).toEqual(new Date(2026, 2, 29))
      expect(new Date(`${dateTo?.replace(' ', 'T')}Z`)).toEqual(new Date(2026, 2, 29, 23, 59, 59))
    } finally {
      vi.useRealTimers()
    }
  })

  it('leaves the bounds open for "all"', () => {
    expect(getDateRangeParams({ dateRange: 'all', ...none })).toEqual({ dateFrom: null, dateTo: null })
  })
})
