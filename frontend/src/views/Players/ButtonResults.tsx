import { useEffect, useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ipcService, type ButtonReport, type Json } from '@/services/ipcService'
import { heroNamesOf } from '@/utils/heroNames'
import { logError } from '@/utils/log'

export function useButtonReport(players: Json[], hero: string | null, aliases: Json[]) {
  const opponents = useMemo(() => {
    const heroes = new Set(heroNamesOf(hero, aliases))
    return players.filter((player) => !heroes.has(player.name)).map((player): number => player.id)
  }, [players, hero, aliases])
  const [result, setResult] = useState<{ ids: number[]; data: ButtonReport | null }>()
  useEffect(() => {
    if (!opponents.length) return
    let cancelled = false
    ipcService.getButtonReport(opponents).then(({ success, data, error }) => {
      if (!success || !data) throw new Error(error ?? 'Button report unavailable')
      if (!cancelled) setResult({ ids: opponents, data })
    }).catch((error: unknown) => {
      if (cancelled) return
      logError('Failed to load button opens', error)
      setResult({ ids: opponents, data: null })
    })
    return () => { cancelled = true }
  }, [opponents])
  return { opponents, report: result?.ids === opponents ? result.data : undefined }
}

export function ButtonResults({ id, report }: { id: number; report?: ButtonReport | null }) {
  const { t, i18n } = useTranslation()
  const percent = useMemo(() => new Intl.NumberFormat(i18n.language, {
    style: 'percent', maximumFractionDigits: 2,
  }), [i18n.language])
  if (report === undefined) return t('common.loading')
  if (!report) return t('common.error')
  if (!report.players[id]) return t('players.insufficient')

  return (
    <div title={t('players.button_hint', { ...report.rule })} className="space-y-2">
      {report.players[id].map(({ room, probable, sample }) => (
        <div key={room}>
          <div className="flex items-center gap-2 whitespace-nowrap">
            <span>{room}</span>
            {probable === null && <span>{t('players.insufficient')}</span>}
            {probable && (
              <span className="rounded-full bg-primary-500/10 px-2 py-0.5 font-medium text-primary-300">
                {t('players.probable_recreational')}
              </span>
            )}
          </div>
          <div className="mt-1 whitespace-nowrap tabular-nums text-gray-300">
            {sample.opportunities ? t('players.button_counts', {
              total: sample.opportunities, limps: sample.limps, raises: sample.raises,
              limpRate: percent.format(sample.limps / sample.opportunities),
              raiseRate: percent.format(sample.raises / sample.opportunities),
            }) : t('players.button_empty')}
          </div>
        </div>
      ))}
    </div>
  )
}
