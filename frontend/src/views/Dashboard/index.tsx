import { TrendingUp, Zap } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import clsx from 'clsx'
import WinrateChart from '@/components/charts/WinrateChart'
import Card from '@/components/ui/Card'
import LoadingOverlay from '@/components/ui/LoadingOverlay'
import { useAppStore } from '@/stores/appStore'
import { useFilterStore } from '@/stores/filterStore'
import { formatProfit } from '@/utils/formatters'
import ChipVariance from './components/ChipVariance'
import MultipliersCard from './components/MultipliersCard'
import RangeAdherenceCard from './components/RangeAdherenceCard'
import { dashboardRoi } from './dashboardRoi'
import SessionList from './components/SessionList'

const HEADER_CARD_CLASS = 'px-3 py-3'

interface CevRow {
  key: string
  label: string
  cev: { formatted: string; isPositive: boolean; value: number }
  sub?: boolean
}

export default function Dashboard() {
  const { t, i18n } = useTranslation()
  const stats = useAppStore((s) => s.dashboardStats) ?? {}
  const sessions = useAppStore((s) => s.sessions)
  const heroName = useFilterStore((s) => s.heroName)
  const dateRange = useFilterStore((s) => s.dateRange)
  const isLoading = useAppStore((s) => s.isLoading)

  const rangeLabel =
    dateRange === 'all' ? '' : ` (${dateRange === 'custom' ? t('common.date') : t(`dashboard.filters.${dateRange}`)})`

  const winRate = stats.total_tournaments > 0 ? (stats.tournaments_won / stats.total_tournaments) * 100 : 0

  const formatCev = (value: number | undefined) => {
    const cev = stats.total_tournaments > 0 ? ((value ?? 0) / stats.total_tournaments).toFixed(1) : '0'
    const numeric = parseFloat(cev)
    return { formatted: numeric > 0 ? `+${cev}` : cev, isPositive: numeric >= 0, value: numeric }
  }

  const byPosition = stats.cev_by_position ?? {}
  const c = (key: string) => formatCev(byPosition[key])
  const huSb = (byPosition['HU_BTN SB'] || 0) + (byPosition['HU_SB'] || 0)

  const positionGroups: { title: string; rows: CevRow[] }[] = [
    {
      title: '3-Way',
      rows: [
        { key: '3W_BTN', label: 'BTN', cev: c('3W_BTN') },
        { key: '3W_SB', label: 'SB', cev: c('3W_SB') },
        { key: '3W_SB_vs_BTN', label: 'vs BTN', cev: c('3W_SB_vs_BTN'), sub: true },
        { key: '3W_SB_vs_BB', label: 'vs BB', cev: c('3W_SB_vs_BB'), sub: true },
        { key: '3W_BB', label: 'BB', cev: c('3W_BB') },
        { key: '3W_BB_vs_BTN', label: 'vs BTN', cev: c('3W_BB_vs_BTN'), sub: true },
        { key: '3W_BB_vs_SB', label: 'vs SB', cev: c('3W_BB_vs_SB'), sub: true },
      ],
    },
    {
      title: 'Heads-Up',
      rows: [
        { key: 'HU_SB', label: 'SB', cev: formatCev(huSb) },
        { key: 'HU_BB', label: 'BB', cev: c('HU_BB') },
      ],
    },
  ]

  const averages = stats.averages
  const activeMinutes = averages?.active_play_minutes
  const playTime = typeof activeMinutes === 'number'
    ? t('dashboard.play_time_value', { hours: Math.floor(activeMinutes / 60), minutes: activeMinutes % 60 })
    : null
  const activityRows = [
    {
      label: t('dashboard.per_active_day'),
      spins: averages?.spins_per_day,
      profit: averages?.profit_per_day,
      expectedProfit: averages?.ev_profit_per_day,
    },
    {
      label: t('dashboard.per_hour'),
      hint: t('dashboard.active_play_hint'),
      spins: averages?.spins_per_hour,
      profit: averages?.profit_per_hour,
      expectedProfit: averages?.ev_profit_per_hour,
    },
  ]

  const totalProfit = stats.total_profit || 0
  const evProfit = stats.total_ev_profit || 0
  const luckProfit = stats.luck_profit || 0
  const unpriced: number = stats.unpriced_tournaments || 0
  const roi = dashboardRoi(stats.total_buy_ins, stats.total_profit, stats.total_ev_profit, unpriced)
  const roiRows = [
    {
      label: t('dashboard.actual_roi'),
      hint: t('dashboard.actual_roi_hint'),
      value: roi.actual,
      tone: (roi.actual ?? 0) >= 0 ? 'text-profit-positive' : 'text-profit-negative',
    },
    {
      label: t('dashboard.theoretical_roi'),
      hint: t('dashboard.theoretical_roi_hint'),
      value: roi.theoretical,
      tone: 'text-yellow-500',
    },
  ]
  const maxAbsCev = Math.max(1, ...positionGroups.flatMap((g) => g.rows.map((r) => Math.abs(r.cev.value))))

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="page-title">{t('dashboard.title')}</h1>
          <p className="page-subtitle">{t('dashboard.subtitle')}</p>
        </div>
        <LoadingOverlay loading={isLoading} className="ml-auto min-w-0 max-w-full">
          <div role="group" aria-label={t('dashboard.averages')} className="flex flex-wrap gap-3">
            <RangeAdherenceCard className={HEADER_CARD_CLASS} />
            <Card className={HEADER_CARD_CLASS}>
              <dl className="flex gap-5 whitespace-nowrap">
                {roiRows.map(({ label, hint, value, tone }) => (
                  <div
                    key={label}
                    title={hint}
                    className="relative first:after:absolute first:after:inset-y-1 first:after:-right-2.5 first:after:w-px first:after:bg-dark-200"
                  >
                    <dt className="stat-label">{label}</dt>
                    <dd className={clsx(
                      'mt-1',
                      value === null ? 'text-sm leading-6 text-gray-400' : ['font-mono text-base font-semibold', tone],
                    )}>
                      {value === null ? t('dashboard.roi_unavailable') : value.toLocaleString(i18n.language, {
                        style: 'percent', signDisplay: 'exceptZero', minimumFractionDigits: 2, maximumFractionDigits: 2,
                      })}
                    </dd>
                  </div>
                ))}
              </dl>
            </Card>
            <Card className={HEADER_CARD_CLASS}>
              <dl className="whitespace-nowrap" title={t('dashboard.active_play_hint')}>
                <dt className="stat-label">{t('dashboard.play_time')}</dt>
                <dd className="mt-1 font-mono text-base font-semibold text-gray-100">{playTime ?? '—'}</dd>
              </dl>
            </Card>
            {activityRows.map(({ label, hint, spins, profit, expectedProfit }) => (
              <Card key={label} className={HEADER_CARD_CLASS}>
                <dl>
                  <dt className="stat-label" title={hint}>{label}</dt>
                  <dd className="mt-1 flex flex-wrap items-baseline gap-x-2 text-sm">
                    <span className="font-mono text-base font-semibold text-gray-100">
                      {spins?.toLocaleString(undefined, { maximumFractionDigits: 1 }) ?? '—'}
                    </span>
                    <span className="text-gray-400">{t('dashboard.spins')}</span>
                    <span aria-hidden="true" className="h-4 w-px shrink-0 self-center bg-dark-200" />
                    <span title={t('dashboard.net_profit')} className={clsx(
                      'whitespace-nowrap',
                      typeof profit !== 'number' ? 'text-gray-500' : profit >= 0 ? 'text-profit-positive' : 'text-profit-negative',
                    )}>
                      <span className="text-xs">{t('dashboard.net_short')}</span>{' '}
                      <span className="font-mono text-base font-semibold">{formatProfit(profit)}</span>
                    </span>
                    <span aria-hidden="true" className="h-4 w-px shrink-0 self-center bg-dark-200" />
                    <span className="whitespace-nowrap text-yellow-500" title={t('dashboard.ev_profit_hint')}>
                      <span className="text-xs">{t('dashboard.ev_short')}</span>{' '}
                      <span className="font-mono text-base font-semibold">{formatProfit(expectedProfit)}</span>
                    </span>
                  </dd>
                </dl>
              </Card>
            ))}
          </div>
        </LoadingOverlay>
      </div>

      <div className="grid grid-cols-1 xl:grid-cols-[1fr_380px] gap-4 items-stretch">
        <section className="hero-card flex min-w-0 flex-col gap-x-4 lg:grid lg:grid-cols-[minmax(0,1fr)_auto] lg:grid-rows-[auto_auto_auto_1fr]">
          <LoadingOverlay loading={isLoading}>
            <div className="stat-label">{t('dashboard.total_profit') + rangeLabel}</div>
            <div className={clsx('mt-1 font-mono text-5xl font-semibold leading-[1.1]', totalProfit >= 0 ? 'text-profit-positive' : 'text-profit-negative')}>
              {formatProfit(totalProfit)}
            </div>
            <div className="mt-2 flex flex-wrap items-baseline gap-x-3 gap-y-1" title={t('dashboard.ev_profit_hint')}>
              <span className="stat-label">{t('dashboard.ev_profit')}</span>
              <span className={clsx('font-mono text-xl font-semibold', evProfit >= 0 ? 'text-profit-positive' : 'text-profit-negative')}>
                {formatProfit(evProfit)}
              </span>
              <span className="text-xs text-gray-500">
                {t('dashboard.luck_gap')} <span className="font-mono">{formatProfit(luckProfit)}</span>
              </span>
            </div>
            {unpriced > 0 && <p className="mt-2 max-w-md text-xs text-gray-500">{t('dashboard.unpriced_note', { count: unpriced })}</p>}
          </LoadingOverlay>
          <LoadingOverlay loading={isLoading} className="mt-4 min-w-0 lg:col-start-2 lg:row-start-1 lg:row-span-3 lg:mt-0">
            <div className="flex min-w-0 flex-col gap-3">
              <div className="flex flex-wrap gap-x-5 gap-y-2 xl:gap-x-10">
                <HeroStat label={t('dashboard.win_rate') + rangeLabel} value={`${winRate.toFixed(2)} %`} />
                <HeroStat label={t('common.tournaments')} value={(stats.total_tournaments || 0).toLocaleString()} />
                <HeroStat
                  label={t('dashboard.chips_ev_avg')}
                  value={(stats.avg_chips_ev || 0).toLocaleString()}
                  tone={(stats.avg_chips_ev || 0) >= 0 ? 'positive' : 'negative'}
                />
              </div>
              <div aria-hidden="true" className="h-px bg-white/[0.15]" />
              <ChipVariance residuals={stats.chip_residuals} volume={stats.total_tournaments} totalEv={stats.total_ev} />
            </div>
          </LoadingOverlay>

          <div className="mt-5">
            <h2 className="text-[15px] font-semibold text-gray-100">
              {t('dashboard.chip_evolution')} <span className="font-normal text-gray-500">· {t('dashboard.profit_ev')}</span>
            </h2>
          </div>
          {heroName && stats.total_hands > 0 ? (
            <WinrateChart />
          ) : (
            <div className="col-span-full row-start-4 flex flex-col items-center justify-center flex-1 min-h-[420px] text-gray-500">
              <TrendingUp className="w-8 h-8 mb-3 opacity-50" />
              <p className="font-medium mb-1">{heroName ? t('dashboard.no_data') : t('dashboard.no_hero')}</p>
              <p className="text-xs">{heroName ? t('dashboard.no_data_chart') : t('dashboard.select_hero_prompt')}</p>
            </div>
          )}
        </section>

        <div className="flex flex-col gap-4 min-w-0">
          <Card title={t('dashboard.cev_per_positions')}>
            <LoadingOverlay loading={isLoading}>
              {positionGroups.map((group) => (
                <div key={group.title}>
                  <div className="mt-3 mb-0.5 text-[11px] uppercase tracking-[.06em] text-gray-500">{group.title}</div>
                  {group.rows.map((row) => (
                    <CevBarRow key={row.key} row={row} maxAbs={maxAbsCev} />
                  ))}
                </div>
              ))}
            </LoadingOverlay>
          </Card>

          <Card title={t('dashboard.recent_sessions')} subtitle={t('dashboard.latest_games')} className="flex-1 flex flex-col min-h-[240px]">
            {heroName ? (
              <LoadingOverlay loading={isLoading} className="flex flex-1 flex-col">
                <SessionList sessions={sessions} />
              </LoadingOverlay>
            ) : (
              <div className="flex flex-col items-center justify-center flex-1 text-gray-500 py-8">
                <Zap className="w-8 h-8 mb-3 opacity-50" />
                <p className="font-medium mb-1">{t('dashboard.no_sessions')}</p>
                <p className="text-xs">{t('dashboard.select_hero_sessions')}</p>
              </div>
            )}
          </Card>
        </div>
      </div>

      <MultipliersCard />
    </div>
  )
}

function HeroStat({ label, value, tone }: { label: string; value: string; tone?: 'positive' | 'negative' }) {
  return (
    <div>
      <div className="stat-label">{label}</div>
      <div className={clsx('mt-1 font-mono text-xl font-semibold xl:text-[28px] xl:leading-tight', tone === 'positive' && 'text-profit-positive', tone === 'negative' && 'text-profit-negative', !tone && 'text-gray-100')}>
        {value}
      </div>
    </div>
  )
}

/** One position: a bar growing right (profit) or left (loss) from a centre line. */
function CevBarRow({ row, maxAbs }: { row: CevRow; maxAbs: number }) {
  const widthPercent = Math.min(50, (Math.abs(row.cev.value) / maxAbs) * 50)
  return (
    <div className={clsx('flex items-center gap-2.5 py-1', row.sub && 'pl-4')}>
      <span className={clsx('w-14', row.sub ? 'text-xs text-gray-500' : 'text-[13px] text-gray-100')}>{row.label}</span>
      <span className="relative h-2 flex-1 rounded bg-dark-300">
        <span
          className={clsx('absolute inset-y-0 rounded', row.cev.isPositive ? 'bg-profit-positive' : 'bg-profit-negative')}
          style={row.cev.isPositive ? { left: '50%', width: `${widthPercent}%` } : { right: '50%', width: `${widthPercent}%` }}
        />
        <span className="absolute -inset-y-[3px] left-1/2 w-px bg-dark-100" />
      </span>
      <span className={clsx('w-14 text-right font-mono text-xs font-medium', row.cev.isPositive ? 'text-profit-positive' : 'text-profit-negative')}>
        {row.cev.formatted}
      </span>
    </div>
  )
}
