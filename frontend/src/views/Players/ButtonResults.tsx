import { useEffect, useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ipcService, type ButtonReport, type Json } from '@/services/ipcService'
import { logError } from '@/utils/log'

export function useButtonReport(players: Json[]) {
  const ids = useMemo(() => players.map((player): number => player.id), [players])
  const [result, setResult] = useState<{ ids: number[]; data: ButtonReport | null }>()
  useEffect(() => {
    if (!ids.length) return
    let cancelled = false
    ipcService.getButtonReport(ids).then(({ success, data, error }) => {
      if (!success || !data) throw new Error(error ?? 'Button report unavailable')
      if (!cancelled) setResult({ ids, data })
    }).catch((error: unknown) => {
      if (cancelled) return
      logError('Failed to load button opens', error)
      setResult({ ids, data: null })
    })
    return () => { cancelled = true }
  }, [ids])
  return result?.ids === ids ? result.data : undefined
}

const percent = new Intl.NumberFormat('en-US', { style: 'percent', maximumFractionDigits: 2 })

export function ButtonResults({ id, report }: { id: number; report?: ButtonReport | null }) {
  const { t } = useTranslation()
  if (report === undefined) return t('common.loading')
  if (!report) return t('common.error')

  const rates = (sample?: ButtonReport['players'][number][number]['sample']) => {
    const total = sample?.opportunities ?? 0
    const format = (count: number) => total ? percent.format(count / total) : '—'
    const limps = sample?.limps ?? 0
    const raises = sample?.raises ?? 0
    return t('players.button_rates', {
      limpRate: format(limps),
      raiseRate: format(raises),
      foldRate: format(total - limps - raises),
    })
  }
  const rooms = report.players[id]
  if (!rooms?.length) {
    return <span className="whitespace-nowrap tabular-nums text-gray-300" title={t('players.button_hint')}>{rates()}</span>
  }

  return (
    <div title={t('players.button_hint')} className="space-y-2">
      {rooms.map(({ room, sample }) => (
        <div key={room}>
          <div className="whitespace-nowrap">{room}</div>
          <div className="mt-1 whitespace-nowrap tabular-nums text-gray-300">{rates(sample)}</div>
        </div>
      ))}
    </div>
  )
}
