import type { TableSelection } from '@/utils/tableSelection'
import type { BuyInParam } from '@/utils/buyInSelection'
import { create } from 'zustand'
import { ipcService } from '@/services/ipcService'
import type { DateRangeParams } from '@/stores/filterStore'
import type { AdherenceSummary, NoRangeHand, OpponentFilter, ScenarioDetail } from '@/utils/rangeAdherence'
import { logError } from '@/utils/log'

interface RangeAdherenceState {
  /** The period of the last read: the app's global date filter. */
  range: DateRangeParams
  /** Fish, regulars or both: the opponent filter of the report. */
  opponent: OpponentFilter
  summary: AdherenceSummary | null
  selectedScenarioId: number | null
  detail: ScenarioDetail | null
  loading: boolean
  /** The scenario detail is being read (the summary is already there). */
  detailLoading: boolean
  /** The last summary read failed. */
  failed: boolean
  /** Reads the summary of `heroName` over `range`, then the selected scenario. */
  load: (heroName: string | null, range: DateRangeParams) => Promise<void>
  select: (scenarioId: number | null, heroName: string | null) => Promise<void>
  setOpponent: (opponent: OpponentFilter) => void
  /** The dashboard card's own read: its buy-in and table filters apply, both opponent kinds. */
  dashboardSummary: AdherenceSummary | null
  dashboardLoading: boolean
  loadDashboard: (heroName: string | null, range: DateRangeParams, buyIn: BuyInParam, tables: TableSelection) => Promise<void>
  /** The hands behind the expanded "without a range" line, and the line key they belong to. */
  noRangeHands: NoRangeHand[] | null
  noRangeHandsKey: string | null
  noRangeHandsLoading: boolean
  loadNoRangeHands: (heroName: string, format: string, heroPosition: string, line: string) => Promise<void>
  clearNoRangeHands: () => void
}

// Only the answer to the latest request is kept: a slow older one must not overwrite it.
let summaryRequest = 0
let detailRequest = 0
let dashboardRequest = 0
let noRangeHandsRequest = 0

export const useRangeAdherenceStore = create<RangeAdherenceState>((set, get) => {
  const loadDetail = async (heroName: string, scenarioId: number | null) => {
    const request = ++detailRequest
    if (scenarioId === null) return set({ detail: null, detailLoading: false })
    const { dateFrom, dateTo } = get().range
    set({ detailLoading: true })
    try {
      const result = await ipcService.getRangeAdherenceScenario(scenarioId, heroName, dateFrom, dateTo)
      if (request === detailRequest) set({ detail: result.success ? (result.data as ScenarioDetail) : null })
    } catch (error) {
      logError('Failed to load the range detail:', error)
    } finally {
      if (request === detailRequest) set({ detailLoading: false })
    }
  }

  return {
    range: { dateFrom: null, dateTo: null },
    opponent: 'all',
    summary: null,
    selectedScenarioId: null,
    detail: null,
    loading: false,
    detailLoading: false,
    failed: false,
    dashboardSummary: null,
    dashboardLoading: false,
    noRangeHands: null,
    noRangeHandsKey: null,
    noRangeHandsLoading: false,

    load: async (heroName, range) => {
      const request = ++summaryRequest
      set({ range })
      if (!heroName) return set({ summary: null, detail: null, selectedScenarioId: null, noRangeHands: null, noRangeHandsKey: null })
      set({ loading: true, failed: false, noRangeHands: null, noRangeHandsKey: null })
      try {
        const result = await ipcService.getRangeAdherence(heroName, range.dateFrom, range.dateTo, get().opponent === 'all' ? null : get().opponent)
        if (request !== summaryRequest) return
        const summary = result.success ? (result.data as AdherenceSummary) : null
        if (!result.success) set({ failed: true })
        const current = get().selectedScenarioId
        const keep = summary?.scenarios.find((s) => s.scenarioId === current)
        const selected = keep?.scenarioId ?? summary?.scenarios[0]?.scenarioId ?? null
        set({ summary, selectedScenarioId: selected })
        await loadDetail(heroName, selected)
      } catch (error) {
        logError('Failed to load the range adherence:', error)
        if (request === summaryRequest) set({ failed: true })
      } finally {
        if (request === summaryRequest) set({ loading: false })
      }
    },

    setOpponent: (opponent) => set({ opponent, noRangeHands: null, noRangeHandsKey: null }),

    loadDashboard: async (heroName, range, buyIn, tables) => {
      const request = ++dashboardRequest
      if (!heroName) return set({ dashboardSummary: null, dashboardLoading: false })
      set({ dashboardLoading: true })
      try {
        const result = await ipcService.getRangeAdherence(heroName, range.dateFrom, range.dateTo, null, buyIn, tables)
        if (request !== dashboardRequest) return
        set({ dashboardSummary: result.success ? (result.data as AdherenceSummary) : null })
      } catch (error) {
        logError('Failed to load the dashboard range adherence:', error)
        if (request === dashboardRequest) set({ dashboardSummary: null })
      } finally {
        if (request === dashboardRequest) set({ dashboardLoading: false })
      }
    },

    select: async (scenarioId, heroName) => {
      set({ selectedScenarioId: scenarioId })
      if (heroName) await loadDetail(heroName, scenarioId)
    },

    loadNoRangeHands: async (heroName, format, heroPosition, line) => {
      const request = ++noRangeHandsRequest
      const key = `${format}-${heroPosition}-${line}`
      const { dateFrom, dateTo } = get().range
      set({ noRangeHandsLoading: true, noRangeHandsKey: key })
      try {
        const result = await ipcService.getRangeAdherenceNoRangeHands(
          heroName,
          format,
          heroPosition,
          line,
          dateFrom,
          dateTo,
          get().opponent === 'all' ? null : get().opponent,
        )
        if (request !== noRangeHandsRequest) return
        const data = result.success ? (result.data as { hands: NoRangeHand[] }) : null
        set({ noRangeHands: data?.hands ?? null })
      } catch (error) {
        logError('Failed to load the no-range hands:', error)
        if (request === noRangeHandsRequest) set({ noRangeHands: null })
      } finally {
        if (request === noRangeHandsRequest) set({ noRangeHandsLoading: false })
      }
    },

    clearNoRangeHands: () => {
      noRangeHandsRequest++
      set({ noRangeHands: null, noRangeHandsKey: null, noRangeHandsLoading: false })
    },
  }
})
