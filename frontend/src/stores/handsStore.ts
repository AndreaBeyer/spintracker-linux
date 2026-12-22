import { create } from 'zustand'
import { ipcService, type Json } from '@/services/ipcService'
import { buyInParam, currentDateRange, useFilterStore } from './filterStore'
import { logError } from '@/utils/log'

export type ViewMode = 'tournaments' | 'hands'

interface HandsFilters {
  multiplier: number | null
  position: string | null
  result: string | null
  minPot: number | null
  maxPot: number | null
  sortBy: string
  /** Only the hands where the hero left their own range. */
  rangeDeviation: boolean
}

interface HandsState {
  tournaments: Json[]
  totalTournaments: number
  handsList: Json[]
  totalHandsCount: number
  isLoading: boolean
  isLoadingHands: boolean
  isLoadingHand: boolean
  currentPage: number
  pageSize: number
  filters: HandsFilters
  viewMode: ViewMode
  selectedHand: Json | null
  selectedTournament: Json | null
  tournamentHands: Json[]
  loadTournaments: () => Promise<void>
  loadHandsList: () => Promise<void>
  loadData: () => Promise<void>
  loadTournamentHands: (gameId: string | number, room: string) => Promise<Json[]>
  showMultiplier: (multiplier: number) => void
  setViewMode: (mode: ViewMode) => void
  setPage: (page: number) => void
  setSortBy: (sortBy: string) => void
  setFilters: (updates: Partial<HandsFilters>) => void
  selectHand: (handId: string | number | null) => Promise<void>
  selectTournament: (tournament: Json | null) => void
  clearSelection: () => void
}

// Only the answer to the latest request is kept: a slow older one must not overwrite it.
let tournamentsRequest = 0
let handsRequest = 0
let tournamentHandsRequest = 0

export const useHandsStore = create<HandsState>((set, get) => ({
  tournaments: [],
  totalTournaments: 0,
  handsList: [],
  totalHandsCount: 0,
  isLoading: false,
  isLoadingHands: false,
  isLoadingHand: false,
  currentPage: 1,
  pageSize: 50,
  filters: { multiplier: null, position: null, result: null, minPot: null, maxPot: null, sortBy: 'date_desc', rangeDeviation: false },
  viewMode: 'tournaments',
  selectedHand: null,
  selectedTournament: null,
  tournamentHands: [],

  loadTournaments: async () => {
    const request = ++tournamentsRequest
    set({ isLoading: true })
    const { heroName, buyIn, simultaneousTables } = useFilterStore.getState()
    const { dateFrom, dateTo } = currentDateRange()
    const { currentPage, pageSize, filters } = get()

    try {
      const result = await ipcService.getTournaments({
        page: currentPage,
        limit: pageSize,
        heroName,
        sortBy: filters.sortBy,
        dateFrom,
        dateTo,
        buyIn: buyInParam(buyIn),
        simultaneousTables,
        multiplier: filters.multiplier,
        result: filters.result,
        minPot: filters.minPot,
        maxPot: filters.maxPot,
      })
      if (request === tournamentsRequest && result?.success && result.data) {
        set({ tournaments: result.data.tournaments ?? [], totalTournaments: result.data.total ?? 0 })
      }
    } catch (error) {
      logError('Failed to load tournaments:', error)
    } finally {
      if (request === tournamentsRequest) set({ isLoading: false })
    }
  },

  loadHandsList: async () => {
    const request = ++handsRequest
    set({ isLoading: true })
    const { heroName, buyIn } = useFilterStore.getState()
    const { dateFrom, dateTo } = currentDateRange()
    const { currentPage, pageSize, filters } = get()

    try {
      const result = await ipcService.getHands({
        page: currentPage,
        limit: pageSize,
        heroName,
        buyIn: buyInParam(buyIn),
        dateFrom,
        dateTo,
        result: filters.result,
        sortBy: filters.sortBy,
        rangeDeviation: filters.rangeDeviation,
      })
      if (request === handsRequest && result?.success && result.data) {
        set({ handsList: result.data.hands ?? [], totalHandsCount: result.data.total ?? 0 })
      }
    } catch (error) {
      logError('Failed to load hands list:', error)
    } finally {
      if (request === handsRequest) set({ isLoading: false })
    }
  },

  loadData: () => (get().viewMode === 'tournaments' ? get().loadTournaments() : get().loadHandsList()),

  loadTournamentHands: async (gameId, room) => {
    const request = ++tournamentHandsRequest
    const { heroName } = useFilterStore.getState()
    set({ isLoadingHands: true, tournamentHands: [] })
    try {
      const result = await ipcService.getTournamentHands(gameId, heroName)
      if (request !== tournamentHandsRequest || heroName !== useFilterStore.getState().heroName) return []
      // Tournament numbers are only unique within a room.
      const rows = result?.success ? (result.data ?? []).filter((hand: Json) => (hand.room ?? 'Unknown') === room) : []
      set({ tournamentHands: rows })
      return rows
    } catch (error) {
      logError('Failed to load tournament hands:', error)
      return []
    } finally {
      if (request === tournamentHandsRequest) set({ isLoadingHands: false })
    }
  },

  // History loads the first page on mount. A previous win/loss filter would hide part of the row.
  showMultiplier: (multiplier) => {
    set((state) => ({
      viewMode: 'tournaments',
      currentPage: 1,
      filters: { ...state.filters, multiplier, result: null },
      selectedHand: null,
      selectedTournament: null,
      tournamentHands: [],
      tournaments: [],
      totalTournaments: 0,
    }))
  },

  setViewMode: (viewMode) => {
    set({ viewMode, currentPage: 1 })
    void get().loadData()
  },

  setPage: (currentPage) => {
    set({ currentPage })
    void get().loadData()
  },

  setSortBy: (sortBy) => {
    set((state) => ({ filters: { ...state.filters, sortBy }, currentPage: 1 }))
    void get().loadData()
  },

  setFilters: (updates) => {
    set((state) => ({ filters: { ...state.filters, ...updates }, currentPage: 1 }))
    void get().loadData()
  },

  selectHand: async (handId) => {
    if (!handId) return set({ selectedHand: null })

    set({ isLoadingHand: true, selectedHand: null })
    try {
      const result = await ipcService.getHandDetails(handId, useFilterStore.getState().heroName)
      if (result.success) set({ selectedHand: result.data })
    } catch (error) {
      logError('Failed to load hand details:', error)
    } finally {
      set({ isLoadingHand: false })
    }
  },

  selectTournament: (tournament) => {
    set({ selectedTournament: tournament })
    if (tournament) void get().loadTournamentHands(tournament.gameId ?? tournament.GameId, tournament.room ?? tournament.Room)
    else set({ tournamentHands: [] })
  },

  clearSelection: () => set({ selectedHand: null, selectedTournament: null, tournamentHands: [] }),
}))
