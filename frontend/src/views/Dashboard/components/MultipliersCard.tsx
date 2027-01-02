import { useAppStore } from '@/stores/appStore'
import { useEffect, useState } from 'react'
import { TrendingDown, TrendingUp } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useNavigate } from 'react-router-dom'
import { useHandsStore } from '@/stores/handsStore'
import clsx from 'clsx'
import Card from '@/components/ui/Card'
import LoadingOverlay from '@/components/ui/LoadingOverlay'
import { ipcService, type Json } from '@/services/ipcService'
import { buyInParam, currentDateRange, useFilterStore } from '@/stores/filterStore'
import { logError } from '@/utils/log'

const FETCH_DEBOUNCE_MS = 300
// Win rates (%) separating good / average / losing results over a Spin sample.
const GOOD_WIN_RATE = 38
const AVERAGE_WIN_RATE = 35
// Multipliers from which a badge gets a stronger colour.
const MULTIPLIER_TIERS: { from: number; className: string }[] = [
  { from: 100, className: 'bg-primary-500 text-onprimary' },
  { from: 25, className: 'bg-purple-600 text-gray-100' },
  { from: 10, className: 'bg-primary-500 text-onprimary' },
  { from: 4, className: 'bg-green-600 text-white' },
]
const DEFAULT_BADGE = 'bg-dark-300 text-gray-400'

const badgeClass = (multiplier: number) => MULTIPLIER_TIERS.find((tier) => multiplier >= tier.from)?.className ?? DEFAULT_BADGE

const winRateClass = (winRate: number) => (winRate >= GOOD_WIN_RATE ? 'text-profit-positive' : winRate >= AVERAGE_WIN_RATE ? 'text-primary-400' : 'text-profit-negative')

const headerCell = 'px-3.5 py-2.5 text-[11px] font-medium uppercase tracking-[.06em] text-gray-500'

/** Results by Spin multiplier, for the hero and the period selected in the filters. */
export default function MultipliersCard() {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const showMultiplier = useHandsStore((s) => s.showMultiplier)
  const heroName = useFilterStore((s) => s.heroName)
  const lastUpdate = useAppStore((s) => s.lastUpdate)
  const dateRange = useFilterStore((s) => s.dateRange)
  const selectedSession = useFilterStore((s) => s.selectedSession)
  const simultaneousTables = useFilterStore((s) => s.simultaneousTables)
  const buyIn = useFilterStore((s) => s.buyIn)
  const customDateFrom = useFilterStore((s) => s.customDateFrom)
  const customDateTo = useFilterStore((s) => s.customDateTo)
  const [stats, setStats] = useState<Json[]>([])
  const [isLoading, setIsLoading] = useState(true)

  useEffect(() => {
    if (!heroName) {
      setStats([])
      setIsLoading(false)
      return
    }
    let cancelled = false
    // Loading starts with the filter change, not after the debounce, so stale rows are never shown as current.
    setStats([])
    setIsLoading(true)
    const timer = setTimeout(async () => {
      try {
        const { dateFrom, dateTo } = currentDateRange()
        const res = await ipcService.getMultiplierStats({ heroName, dateFrom, dateTo, simultaneousTables, buyIn: buyInParam(buyIn) })
        if (!cancelled && res.success) setStats(res.data ?? [])
      } catch (error) {
        logError('Failed to fetch multiplier stats:', error)
      } finally {
        if (!cancelled) setIsLoading(false)
      }
    }, FETCH_DEBOUNCE_MS)
    return () => {
      cancelled = true
      clearTimeout(timer)
    }
  }, [simultaneousTables, heroName, dateRange, selectedSession, customDateFrom, customDateTo, buyIn, lastUpdate])

  const totalGames = stats.reduce((sum, s) => sum + s.totalCount, 0)
  const totalWins = stats.reduce((sum, s) => sum + s.winCount, 0)
  const globalWinRate = totalGames === 0 ? 0 : (totalWins / totalGames) * 100

  return (
    <Card
      title={t('multipliers.title')}
      subtitle={t('multipliers.subtitle')}
      header={
        totalGames > 0 ? (
          <div className="flex items-center gap-4 text-right text-xs text-gray-400">
            <span>
              {t('multipliers.total')} <span className="font-mono text-sm font-semibold text-gray-100">{totalGames}</span>
            </span>
            <span>
              {t('multipliers.win_rate')} <span className={clsx('font-mono text-sm font-bold', winRateClass(globalWinRate))}>{globalWinRate.toFixed(2)}%</span>
            </span>
          </div>
        ) : undefined
      }
    >
      <LoadingOverlay loading={isLoading}>
      {stats.length === 0 ? (
        <p className="py-6 text-center text-sm text-gray-500">{t('common.no_data')}</p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full border-collapse text-left text-sm">
            <thead>
              <tr className="border-b border-dark-300">
                <th className={headerCell}>{t('multipliers.multiplier')}</th>
                <th className={clsx(headerCell, 'text-center')}>{t('multipliers.total')}</th>
                <th className={clsx(headerCell, 'text-center')}>{t('multipliers.percentage')}</th>
                <th className={clsx(headerCell, 'text-center')}>{t('multipliers.won')}</th>
                <th className={clsx(headerCell, 'text-center')}>{t('multipliers.lost')}</th>
                <th className={clsx(headerCell, 'text-right')}>{t('multipliers.win_rate')}</th>
              </tr>
            </thead>
            <tbody>
              {stats.map((s) => (
                <tr key={s.multiplier} className="cursor-pointer border-t border-[#1f242c] hover:bg-white/5 focus-within:bg-white/5"
                  onClick={() => {
                    showMultiplier(s.multiplier)
                    navigate('/hands')
                  }}
                >
                  <td className="px-4 py-2">
                    <button type="button" aria-label={t('multipliers.open_history', { value: s.multiplier })}
                      className={clsx('inline-flex min-w-[54px] items-center justify-center rounded-md px-2.5 py-0.5 font-mono text-xs font-semibold', badgeClass(s.multiplier))}>×{s.multiplier}</button>
                  </td>
                  <td className="px-4 py-2 text-center font-mono text-gray-100">{s.totalCount}</td>
                  <td className="px-4 py-2">
                    <div className="mx-auto flex w-24 flex-col items-center gap-1">
                      <span className="font-mono text-xs text-gray-300">{s.percentageOfTotal}%</span>
                      <div className="h-1 w-full overflow-hidden rounded-full bg-dark-500">
                        <div className="h-full bg-primary-500/60" style={{ width: `${s.percentageOfTotal}%` }} />
                      </div>
                    </div>
                  </td>
                  <td className="px-4 py-2 text-center">
                    <span className="inline-flex items-center gap-1 font-mono text-profit-positive">
                      <TrendingUp className="h-3.5 w-3.5" />
                      {s.winCount}
                    </span>
                  </td>
                  <td className="px-4 py-2 text-center">
                    <span className="inline-flex items-center gap-1 font-mono text-profit-negative">
                      <TrendingDown className="h-3.5 w-3.5" />
                      {s.lossCount}
                    </span>
                  </td>
                  <td className={clsx('px-4 py-2 text-right font-mono font-semibold', winRateClass(s.winPercentage))}>{s.winPercentage.toFixed(2)}%</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      </LoadingOverlay>
    </Card>
  )
}
