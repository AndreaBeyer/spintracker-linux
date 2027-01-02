import { describe, expect, it, vi } from 'vitest'
import { customPeriodDraft, getDateRangeParams, validCustomPeriod, validOptionalDateBounds } from './filterStore'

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

  it('recomputes today across the new year local midnight', () => {
    vi.useFakeTimers()
    try {
      vi.setSystemTime(new Date(2027, 0, 1, 23, 55))
      const before = getDateRangeParams({ dateRange: 'today', ...none }).dateFrom
      vi.setSystemTime(new Date(2027, 0, 2, 0, 15))
      const after = getDateRangeParams({ dateRange: 'today', ...none }).dateFrom
      expect(before).not.toBe(after)
      const boundary = new Date(2027, 0, 2)
      expect(new Date(after!.replace(' ', 'T') + 'Z').getTime()).toBe(boundary.getTime())
      if (Intl.DateTimeFormat().resolvedOptions().timeZone === 'Europe/Paris') {
        expect(after).toBe('2027-01-01 23:00:00')
      }
    } finally { vi.useRealTimers() }
  })

  it('leaves the bounds open for "all"', () => {
    expect(getDateRangeParams({ dateRange: 'all', ...none })).toEqual({ dateFrom: null, dateTo: null })
  })
})


describe('custom period inputs', () => {
  it('initializes both inputs to the actual local day, not an empty placeholder', () => {
    const now = new Date(2026, 11, 22, 0, 15)
    expect(customPeriodDraft(null, null, now)).toEqual({ from: '2026-12-22', to: '2026-12-22' })
    expect(customPeriodDraft('2026-12-10T12:30', '2026-12-17', now)).toEqual({ from: '2026-12-10', to: '2026-12-17' })
  })

  it('repairs previously saved empty custom periods to today rather than all history', () => {
    vi.useFakeTimers()
    try {
      vi.setSystemTime(new Date(2026, 11, 22, 12))
      const { dateFrom, dateTo } = getDateRangeParams({ dateRange: 'custom', ...none })
      expect(new Date(`${dateFrom?.replace(' ', 'T')}Z`)).toEqual(new Date(2026, 11, 22))
      expect(new Date(`${dateTo?.replace(' ', 'T')}Z`)).toEqual(new Date(2026, 11, 22, 23, 59, 59))
    } finally { vi.useRealTimers() }
  })

  it('prevents applying missing, impossible or reversed date inputs', () => {
    expect(validCustomPeriod('', '')).toBe(false)
    expect(validCustomPeriod('2026-02-31', '2026-03-01')).toBe(false)
    expect(validCustomPeriod('2026-12-23', '2026-12-22')).toBe(false)
    expect(validCustomPeriod('2026-12-22', '2026-12-22')).toBe(true)
  })
})


it('distinguishes an unchecked deletion date from an enabled but empty one', () => {
  expect(validOptionalDateBounds(null, null)).toBe(true)
  expect(validOptionalDateBounds('2026-12-22', null)).toBe(true)
  expect(validOptionalDateBounds(null, '2026-12-22')).toBe(true)
  expect(validOptionalDateBounds('', null)).toBe(false)
  expect(validOptionalDateBounds('2026-12-23', '2026-12-22')).toBe(false)
})
