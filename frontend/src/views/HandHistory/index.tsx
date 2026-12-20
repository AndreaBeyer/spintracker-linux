import { useEffect, useState } from 'react'
import { ChevronLeft, ChevronRight, Users, X } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import clsx from 'clsx'
import Card from '@/components/ui/Card'
import { ipcService } from '@/services/ipcService'
import { useFilterStore } from '@/stores/filterStore'
import { useHandsStore } from '@/stores/handsStore'
import { useReplayerStore } from '@/stores/replayerStore'
import HandDetails from './components/HandDetails'
import HandsTable from './components/HandsTable'
import TournamentsTable from './components/TournamentsTable'

function Pagination({ page, totalPages, onPage }: { page: number; totalPages: number; onPage: (page: number) => void }) {
  const { t } = useTranslation()
  const button = 'h-8 w-8 flex items-center justify-center rounded-lg bg-dark-300 text-gray-100 hover:bg-dark-200 disabled:opacity-50 disabled:cursor-not-allowed'
  return (
    <div className="flex items-center justify-between px-4 py-3 border-t border-dark-200">
      <p className="text-[13px] text-gray-400">{t('hand_history.page_info', { current: page, total: totalPages || 1 })}</p>
      <div className="flex items-center gap-2">
        <button onClick={() => onPage(page - 1)} disabled={page === 1} className={button}><ChevronLeft className="w-4 h-4" /></button>
        <button onClick={() => onPage(page + 1)} disabled={page >= totalPages} className={button}><ChevronRight className="w-4 h-4" /></button>
      </div>
    </div>
  )
}

function Spinner() {
  return (
    <div className="flex items-center justify-center py-20">
      <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-primary-500" />
    </div>
  )
}

export default function HandHistory() {
  const { t } = useTranslation()
  const hands = useHandsStore()
  const heroName = useFilterStore((s) => s.heroName)
  const dateRange = useFilterStore((s) => s.dateRange)
  const simultaneousTables = useFilterStore((s) => s.simultaneousTables)
  const customDateFrom = useFilterStore((s) => s.customDateFrom)
  const customDateTo = useFilterStore((s) => s.customDateTo)
  const buyIn = useFilterStore((s) => s.buyIn)
  const selectedSession = useFilterStore((s) => s.selectedSession)
  const openSingleHandReplayer = useReplayerStore((s) => s.openSingleHandReplayer)
  const openReplayerForQueue = useReplayerStore((s) => s.openReplayerWindowForQueue)

  const { viewMode, filters, setPage, clearSelection } = hands
  const isTournaments = viewMode === 'tournaments'
  const total = isTournaments ? hands.totalTournaments : hands.totalHandsCount
  const totalPages = Math.ceil(total / hands.pageSize)

  useEffect(() => { clearSelection() }, [heroName, clearSelection])

  useEffect(() => {
    setPage(1)
  }, [heroName, dateRange, customDateFrom, customDateTo, buyIn, simultaneousTables, selectedSession, setPage])

  // The "left my range" filter only exists for players who built ranges; its count is for all time.
  const [deviationCount, setDeviationCount] = useState<number | null>(null)
  useEffect(() => {
    let stale = false
    setDeviationCount(null)
    if (!heroName) return undefined
    void ipcService.getRangeAdherence(heroName).then((result) => {
      if (stale || !result.success) return
      const { compared, noRange, deviations } = result.data
      setDeviationCount(compared + noRange > 0 ? deviations : null)
    })
    return () => {
      stale = true
    }
  }, [heroName])

  const handleReplayTournament = async (gameId: string | number, room: string) => {
    const rows = await hands.loadTournamentHands(gameId, room)
    const handIds = rows.map((h) => h.id)
    if (handIds.length) await openReplayerForQueue(handIds, 0, heroName)
  }

  const modeButton = (mode: 'tournaments' | 'hands', label: string) => (
    <button className={clsx('segmented-item', viewMode === mode && 'active')} onClick={() => hands.setViewMode(mode)}>
      {label}
    </button>
  )

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="page-title">{t('hand_history.title')}</h1>
          <p className="page-subtitle">
            {isTournaments
              ? t('hand_history.total_tournaments', { total: hands.totalTournaments.toLocaleString() })
              : t('hand_history.total_hands', { total: hands.totalHandsCount.toLocaleString() })}
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2.5">
          <div className="segmented">
            {modeButton('tournaments', t('hand_history.by_tournaments'))}
            {modeButton('hands', t('hand_history.by_hands'))}
          </div>
          {isTournaments && filters.multiplier !== null && (
            <button
              type="button"
              className="pill !border-primary-500 !bg-primary-500/15 !text-primary-400"
              aria-label={t('multipliers.remove_filter', { value: filters.multiplier })}
              onClick={() => hands.setFilters({ multiplier: null })}
            >
              {t('multipliers.active_filter', { value: filters.multiplier })}
              <X className="h-4 w-4" aria-hidden="true" />
            </button>
          )}
          {!isTournaments && deviationCount !== null && (
            <button
              className={clsx('pill', filters.rangeDeviation && '!border-deviation !bg-deviation/15 !text-deviation')}
              aria-pressed={filters.rangeDeviation}
              onClick={() => hands.setFilters({ rangeDeviation: !filters.rangeDeviation })}
            >
              {t('hand_history.range_deviation', { count: deviationCount })}
            </button>
          )}
          <select className="select w-36" value={filters.result || ''} onChange={(e) => hands.setFilters({ result: e.target.value || null })}>
            <option value="">{t('common.result')}</option>
            <option value="won">{t('common.won')}</option>
            <option value="lost">{t('common.lost')}</option>
          </select>
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-[2fr_1fr] gap-4 items-start">
        <div>
          <Card padding="none" className="overflow-hidden">
            {hands.isLoading ? (
              <Spinner />
            ) : isTournaments && hands.tournaments.length > 0 ? (
              <>
                <TournamentsTable
                  tournaments={hands.tournaments}
                  selectedTournament={hands.selectedTournament}
                  tournamentHands={hands.tournamentHands}
                  isLoadingHands={hands.isLoadingHands}
                  sortBy={filters.sortBy}
                  onSelectTournament={hands.selectTournament}
                  onSelectHand={(id) => void hands.selectHand(id)}
                  onSort={hands.setSortBy}
                  onReplayTournament={handleReplayTournament}
                  onReplayHand={(id) => void openSingleHandReplayer(id, heroName)}
                />
                <Pagination page={hands.currentPage} totalPages={totalPages} onPage={hands.setPage} />
              </>
            ) : !isTournaments && hands.handsList.length > 0 ? (
              <>
                <HandsTable
                  hands={hands.handsList}
                  selectedHand={hands.selectedHand}
                  sortBy={filters.sortBy}
                  onSelectHand={(id) => void hands.selectHand(id)}
                  onReplayHand={(id) => void openSingleHandReplayer(id, heroName)}
                  onSort={hands.setSortBy}
                />
                <Pagination page={hands.currentPage} totalPages={totalPages} onPage={hands.setPage} />
              </>
            ) : (
              <div className="flex flex-col items-center justify-center py-20 text-gray-400">
                <Users className="w-12 h-12 mb-4 opacity-50" />
                <p className="text-lg font-medium mb-2">{t('hand_history.no_hands')}</p>
                <p className="text-sm">{t('hand_history.import_prompt')}</p>
              </div>
            )}
          </Card>
        </div>

        <div>
          <Card title={t('hand_history.hand_details')}>
            {hands.isLoadingHand ? (
              <Spinner />
            ) : hands.selectedHand ? (
              <HandDetails hand={hands.selectedHand} onClose={() => void hands.selectHand(null)} />
            ) : (
              <p className="text-gray-400 text-center py-8">{t('hand_history.select_prompt')}</p>
            )}
          </Card>
        </div>
      </div>
    </div>
  )
}
