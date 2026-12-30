import { useTranslation } from 'react-i18next'
import { X } from 'lucide-react'
import { useAutoImportStore } from '@/stores/autoImportStore'

export default function BetclicArchiveStatus() {
  const { t } = useTranslation()
  const progress = useAutoImportStore(state => state.archiveProgress)
  const result = useAutoImportStore(state => state.archiveResult)
  const sync = useAutoImportStore(state => state.archiveSync)
  const dismiss = useAutoImportStore(state => state.dismissArchive)
  if (!progress && !result) return null
  const report = result && 'report' in result ? result.report : null

  return (
    <aside role="status" className="fixed bottom-5 right-5 z-[65] max-h-[60vh] w-96 max-w-[90vw] overflow-auto rounded-xl border border-dark-200 bg-dark-400 p-4 text-sm text-gray-200 shadow-xl">
      <div className="mb-2 flex items-center justify-between gap-3">
        <h3 className="font-semibold">{t(progress ? (sync ? 'betclicArchive.syncWorking' : 'betclicArchive.working') : (sync ? 'betclicArchive.syncTitle' : 'betclicArchive.title'))}</h3>
        {!progress && (
          <button type="button" className="btn-icon p-1" aria-label={t('common.close')} onClick={dismiss}>
            <X className="h-4 w-4" />
          </button>
        )}
      </div>
      {progress && progress.total > 0 && (
        <>
          <p className="truncate">{t('betclicArchive.progress', { ...progress })}</p>
          <progress className="mt-2 w-full" max={progress.total} value={progress.total === 1 ? undefined : progress.current - 1} />
        </>
      )}
      {result && 'error' in result && <p className="text-amber-400">{t(`betclicArchive.${result.error}`)}</p>}
      {report && (
        <>
          <p className="mb-3 text-gray-400">{report.days.length ? report.days.join(', ') : t(sync ? 'betclicArchive.syncNoDays' : 'betclicArchive.noDays')}</p>
          <dl className="grid grid-cols-[1fr_auto] gap-1 tabular-nums">
            {(['archived', 'imported', 'duplicates', 'alreadyImported'] as const).filter(key => !sync || key === 'imported' || key === 'alreadyImported').map(key => (
              <div key={key} className="contents">
                <dt>{t(`betclicArchive.${key}`)}</dt><dd>{report[key]}</dd>
              </div>
            ))}
            {report.renamed > 0 && (
              <><dt>{t('betclicArchive.renamed')}</dt><dd>{report.renamed}</dd></>
            )}
            {report.trashed > 0 && (
              <><dt>{t('betclicArchive.trashed')}</dt><dd>{report.trashed}</dd></>
            )}
            <dt>{t('betclicArchive.issues')}</dt><dd>{report.issues.length}</dd>
          </dl>
          {report.trashed === 0 && <p className="mt-3 text-xs text-gray-400">{t(sync ? 'betclicArchive.syncUnchanged' : 'betclicArchive.originalsKept')}</p>}
          {report.issues.length > 0 && (
            <p className="mt-3 whitespace-pre-line break-words text-xs text-amber-400">
              {report.issues.map(([file, reason]) => t('betclicArchive.issue', { file, reason: t(`betclicArchive.${reason}`) })).join('\n')}
            </p>
          )}
        </>
      )}
    </aside>
  )
}
