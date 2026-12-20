import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Info } from 'lucide-react'
import type { chipVariance, ChipSample } from '@/utils/varianceSimulator'
import VarianceWorker from '../chipVariance.worker?worker'

type Bounds = ReturnType<typeof chipVariance>

export default function ChipVariance({ residuals, volume, totalEv }: ChipSample) {
  const { t, i18n } = useTranslation()
  const [result, setResult] = useState<{ sample: number[]; bounds: Bounds }>()
  useEffect(() => {
    if (!residuals || volume < 2) return
    const worker = new VarianceWorker()
    worker.onmessage = ({ data }: MessageEvent<Bounds>) => {
      setResult({ sample: residuals, bounds: data })
      worker.terminate()
    }
    worker.postMessage({ residuals, volume, totalEv })
    return () => worker.terminate()
  }, [residuals, volume, totalEv])

  const bounds = result?.sample === residuals ? result?.bounds : null
  const hint = t(bounds ? 'dashboard.variance_hint' : 'dashboard.variance_missing', { volume })
  return (
    <div title={hint}>
      <div className="flex flex-wrap items-center gap-2 text-sm font-semibold text-gray-200">
        {t('dashboard.cev_variance')}
        <Info size={14} aria-label={hint} />
        <span className="text-xs font-normal text-gray-400">{t('dashboard.chips_per_tournament')}</span>
      </div>
      <dl className="mt-2 flex flex-wrap gap-x-6 gap-y-2 xl:gap-x-12">
        {(['p10', 'p90'] as const).map(key => (
          <div key={key}>
            <dt className="stat-label">{t(`dashboard.variance_${key}`)}</dt>
            <dd className="mt-1 font-mono text-xl font-semibold text-gray-100 xl:text-[28px] xl:leading-tight">
              {bounds ? bounds[key].toLocaleString(i18n.language, {
                minimumFractionDigits: 1, maximumFractionDigits: 1, signDisplay: 'exceptZero',
              }) : t('dashboard.variance_na')}
            </dd>
          </div>
        ))}
      </dl>
    </div>
  )
}
