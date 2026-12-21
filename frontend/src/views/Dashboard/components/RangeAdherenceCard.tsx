import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import clsx from 'clsx'
import Card from '@/components/ui/Card'
import { useAppStore } from '@/stores/appStore'
import { buyInParam, currentDateRange, useFilterStore } from '@/stores/filterStore'
import { useRangeAdherenceStore } from '@/stores/rangeAdherenceStore'
import { RESPECT_COLORS, respectTone } from '@/utils/rangeAdherence'
import { formatNumber } from '@/utils/ranges'

/** The share of the compared decisions that follow the hero's ranges, over the dashboard's filters. */
export default function RangeAdherenceCard({ className }: { className?: string }) {
  const { t, i18n } = useTranslation()
  const hasHydrated = useFilterStore((s) => s.hasHydrated)
  const lastUpdate = useAppStore((s) => s.lastUpdate)
  const { dashboardSummary: summary, dashboardLoading: loading, loadDashboard } = useRangeAdherenceStore()

  // The dashboard reloads its figures on every filter change and import (lastUpdate); the card
  // reads the same filters then. Range and depth-rule changes happen on other pages: the
  // remount reloads against the recomputed checks.
  useEffect(() => {
    if (!hasHydrated) return
    const { heroName, buyIn, simultaneousTables } = useFilterStore.getState()
    void loadDashboard(heroName, currentDateRange(), buyInParam(buyIn), simultaneousTables)
  }, [hasHydrated, lastUpdate, loadDashboard])

  // No recorded range: the card does not exist. Nothing read yet either: no placeholder flash.
  if (summary && !summary.hasRanges) return null
  if (loading && !summary) return null

  const respect = summary?.respect ?? null
  const tone = !loading && respect !== null ? RESPECT_COLORS[respectTone(respect)] : undefined
  const value = loading ? '—' : respect === null ? t('dashboard.range_adherence_na') : `${formatNumber(respect * 100, i18n.language, 1)} %`

  return (
    <Card className={className}>
      <dl className="whitespace-nowrap">
        <div title={t('dashboard.range_adherence_hint')}>
          <dt className="stat-label">{t('dashboard.range_adherence')}</dt>
          <dd className={clsx('mt-1', tone ? 'font-mono text-base font-semibold' : 'text-sm leading-6 text-gray-400')} style={tone ? { color: tone } : undefined}>
            {value}
          </dd>
        </div>
      </dl>
    </Card>
  )
}
