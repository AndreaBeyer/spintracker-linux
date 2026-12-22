import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import { ipcService, type Json } from '@/services/ipcService'
import type { TableSelection } from '@/utils/tableSelection'
import type { BuyInSelection } from '@/utils/buyInSelection'
export { buyInParam } from '@/utils/buyInSelection'

export type DateRange = 'all' | 'today' | 'yesterday' | 'week' | 'month' | 'custom' | 'session'

export interface SessionFilter {
  session_date: string
  session_end: string
  [key: string]: Json
}

interface FilterState {
  heroName: string | null
  aliases: Json[]
  dateRange: DateRange
  customDateFrom: string | null
  customDateTo: string | null
  selectedSession: SessionFilter | null
  simultaneousTables: TableSelection
  setSimultaneousTables: (tables: TableSelection) => void
  buyIn: BuyInSelection
  position: string
  result: string
  hasHydrated: boolean
  setHasHydrated: (state: boolean) => void
  setHeroName: (name: string | null) => void
  setDateRange: (range: DateRange) => void
  setCustomDateRange: (from: string | null, to: string | null) => void
  setSelectedSession: (session: SessionFilter | null) => void
  setBuyIn: (buyIn: BuyInSelection) => void
  setFilters: (updates: Partial<Omit<FilterState, 'aliases' | 'hasHydrated'>>) => void
  resetFilters: () => void
  fetchAliases: () => Promise<void>
}

const pad = (n: number) => n.toString().padStart(2, '0')

/**
 * The backend stores hand times in UTC (as the rooms write them), while the user thinks in local
 * time: a local instant is converted to UTC before being sent as a bound.
 */
function formatDateTime(date: Date): string {
  return `${date.getUTCFullYear()}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())} ${pad(date.getUTCHours())}:${pad(date.getUTCMinutes())}:${pad(date.getUTCSeconds())}`
}

function startOfDay(date: Date): Date {
  const d = new Date(date)
  d.setHours(0, 0, 0, 0)
  return d
}

// Older saved filters may still contain a local time.
export function customDateOnly(value: string | null): string {
  return value?.split('T')[0] ?? ''
}

function localDateOnly(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
}

function validCustomDate(value: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false
  const parsed = new Date(`${value}T12:00:00`)
  return !Number.isNaN(parsed.getTime()) && localDateOnly(parsed) === value
}

/** Seed the date inputs with real local dates, never WebKit's empty-input placeholder. */
export function customPeriodDraft(from: string | null, to: string | null, now = new Date()) {
  const today = localDateOnly(now)
  const start = customDateOnly(from)
  const end = customDateOnly(to)
  const validStart = validCustomDate(start) ? start : null
  const validEnd = validCustomDate(end) ? end : null
  return {
    from: validStart ?? (validEnd && validEnd < today ? validEnd : today),
    to: validEnd ?? (validStart && validStart > today ? validStart : today),
  }
}

export function validCustomPeriod(from: string, to: string): boolean {
  return validCustomDate(from) && validCustomDate(to) && from <= to
}

/** Null is an explicitly disabled bound; an enabled but empty input is invalid. */
export function validOptionalDateBounds(from: string | null, to: string | null): boolean {
  return (from === null || validCustomDate(from)) && (to === null || validCustomDate(to))
    && (from === null || to === null || from <= to)
}

function customBound(value: string | null, edge: 'start' | 'end'): string | null {
  if (!value) return null
  const local = new Date(`${customDateOnly(value)}T${edge === 'start' ? '00:00:00' : '23:59:59'}`)
  return Number.isNaN(local.getTime()) ? null : formatDateTime(local)
}

export interface DateRangeParams {
  dateFrom: string | null
  dateTo: string | null
}

/** Resolves the active date range into the `from`/`to` pair the backend expects. */
export function getDateRangeParams(
  state: Pick<FilterState, 'dateRange' | 'customDateFrom' | 'customDateTo' | 'selectedSession'>,
): DateRangeParams {
  const { dateRange, customDateFrom, customDateTo, selectedSession } = state
  const now = new Date()

  switch (dateRange) {
    case 'today':
      return { dateFrom: formatDateTime(startOfDay(now)), dateTo: null }
    case 'yesterday': {
      const start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1)
      const end = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 0, 0, -1)
      return { dateFrom: formatDateTime(start), dateTo: formatDateTime(end) }
    }
    case 'week': {
      const day = now.getDay()
      const monday = new Date(now)
      monday.setDate(monday.getDate() - day + (day === 0 ? -6 : 1))
      return { dateFrom: formatDateTime(startOfDay(monday)), dateTo: null }
    }
    case 'month':
      return { dateFrom: formatDateTime(new Date(now.getFullYear(), now.getMonth(), 1)), dateTo: null }
    case 'custom': {
      const dateFrom = customBound(customDateFrom, 'start')
      const dateTo = customBound(customDateTo, 'end')
      // Older versions could save an entirely empty custom range. Treat it as today's full day.
      if (!dateFrom && !dateTo) {
        const { from, to } = customPeriodDraft(null, null, now)
        return { dateFrom: customBound(from, 'start'), dateTo: customBound(to, 'end') }
      }
      return { dateFrom, dateTo }
    }
    case 'session':
      return selectedSession
        ? { dateFrom: selectedSession.session_date, dateTo: selectedSession.session_end }
        : { dateFrom: null, dateTo: null }
    default:
      return { dateFrom: null, dateTo: null }
  }
}

export const useFilterStore = create<FilterState>()(
  persist(
    (set) => ({
      heroName: null,
      aliases: [],
      dateRange: 'month',
      customDateFrom: null,
      customDateTo: null,
      selectedSession: null,
      buyIn: 'all',
      simultaneousTables: null,
      position: 'all',
      result: 'all',
      hasHydrated: false,

      setHasHydrated: (hasHydrated) => set({ hasHydrated }),
      setHeroName: (heroName) => set({ heroName }),
      setDateRange: (dateRange) =>
        set(
          dateRange !== 'custom' && dateRange !== 'session'
            ? { dateRange, customDateFrom: null, customDateTo: null, selectedSession: null }
            : { dateRange },
        ),
      setCustomDateRange: (customDateFrom, customDateTo) =>
        set({ dateRange: 'custom', customDateFrom, customDateTo, selectedSession: null }),
      setSelectedSession: (session) =>
        set(session === null ? { dateRange: 'all', selectedSession: null } : { dateRange: 'session', selectedSession: session }),
      setSimultaneousTables: (simultaneousTables) => set({ simultaneousTables }),
      setBuyIn: (buyIn) => set({ buyIn }),
      setFilters: (updates) => set(updates),
      resetFilters: () =>
        set({
          dateRange: 'all',
          customDateFrom: null,
          customDateTo: null,
          selectedSession: null,
          buyIn: 'all',
          simultaneousTables: null,
          position: 'all',
          result: 'all',
        }),
      fetchAliases: async () => {
        const res = await ipcService.getAliases()
        if (res?.success) set({ aliases: res.data })
      },
    }),
    {
      name: 'poker-filters-storage',
      partialize: (state) => ({
        heroName: state.heroName,
        dateRange: state.dateRange,
        customDateFrom: state.customDateFrom,
        customDateTo: state.customDateTo,
        buyIn: state.buyIn,
        selectedSession: state.selectedSession,
      }),
      onRehydrateStorage: () => (state) => state?.setHasHydrated(true),
    },
  ),
)

/** Convenience for non-component code: resolves the current range from the store. */
export function currentDateRange(): DateRangeParams {
  return getDateRangeParams(useFilterStore.getState())
}
