import clsx from 'clsx'
import { useTranslation } from 'react-i18next'
import type { ChartMode } from '@/utils/chartPoints'

export default function WinrateChartHeading({ mode = 'chips' }: { mode?: ChartMode }) {
  const { t } = useTranslation()
  const tone = (active: boolean) => clsx(active ? 'font-semibold text-gray-100' : 'font-normal text-gray-500')

  return (
    <div className="mt-5">
      <h2 className="text-[15px]">
        <span className={tone(mode === 'chips')}>{t('dashboard.chip_evolution')}</span>
        {' '}<span className="font-normal text-gray-500">·</span>{' '}
        <span className={tone(mode === 'euro')}>{t('dashboard.profit_ev')}</span>
      </h2>
    </div>
  )
}
