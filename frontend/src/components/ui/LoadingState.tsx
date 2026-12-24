import { useTranslation } from 'react-i18next'
import clsx from 'clsx'

const sizes = {
  compact: 'min-h-24 p-3',
  panel: 'min-h-[320px] p-6',
  page: 'min-h-[50vh] p-6',
} as const

interface LoadingStateProps {
  label?: string
  size?: keyof typeof sizes
  className?: string
}

/** Reserve space while replacing data, so the indicator never sits against a collapsed card edge. */
export default function LoadingState({ label, size = 'panel', className }: LoadingStateProps) {
  const { t } = useTranslation()
  return (
    <div role="status" className={clsx('flex w-full min-w-0 flex-col items-center justify-center gap-3 text-center', sizes[size], className)}>
      <div className="spinner shrink-0" aria-hidden="true" />
      <p className="text-sm font-medium text-gray-400">{label ?? t('common.loading')}</p>
    </div>
  )
}
