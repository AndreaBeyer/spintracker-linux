import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { FileArchive, LoaderCircle } from 'lucide-react'
import Modal from '@/components/ui/Modal'
import { ipcService, type CleanZipReport } from '@/services/ipcService'
import { useNotificationStore } from '@/stores/notificationStore'

export default function CleanBetclicZips() {
  const { t } = useTranslation()
  const notify = useNotificationStore((state) => state.addNotification)
  const [busy, setBusy] = useState(false)
  const [report, setReport] = useState<CleanZipReport | null>(null)
  const close = () => setReport(null)
  const label = t(busy ? 'cleanBetclic.working' : 'cleanBetclic.title')

  const clean = async () => {
    setBusy(true)
    try {
      const result = await ipcService.cleanBetclicZips(t('cleanBetclic.title'), t('cleanBetclic.save'))
      if ('cancelled' in result) return
      if ('error' in result) {
        notify({ type: 'error', title: t('cleanBetclic.title'), message: t(`cleanBetclic.${result.error}`) })
        return
      }
      setReport(result)
    } catch {
      notify({ type: 'error', title: t('cleanBetclic.title'), message: t('cleanBetclic.failed') })
    } finally {
      setBusy(false)
    }
  }

  return (
    <>
      <button type="button" className="btn-icon p-2" onClick={clean} disabled={busy} title={label} aria-label={label}>
        {busy ? <LoaderCircle className="h-4 w-4 animate-spin" /> : <FileArchive className="h-4 w-4" />}
      </button>
      {report && (
        <Modal open title={t('cleanBetclic.created')} onClose={close}
          footer={<button className="btn-primary" onClick={close}>{t('common.close')}</button>}>
          <p className="select-text break-all rounded-lg bg-dark-300 p-3 text-sm text-gray-200">{report.path}</p>
          <dl className="mt-4 grid grid-cols-[1fr_auto] gap-2 text-sm tabular-nums">
            <dt>{t('cleanBetclic.kept')}</dt><dd>{report.kept}</dd>
            <dt>{t('cleanBetclic.removed')}</dt><dd>{report.removed}</dd>
            <dt>{t('cleanBetclic.review')}</dt><dd>{report.conflicts.length + report.invalidIds.length}</dd>
          </dl>
          {report.conflicts.length > 0 && (
            <p className="mt-4 select-text text-sm text-amber-400">
              {t('cleanBetclic.conflicts', { positions: report.conflicts.join(', ') })}
            </p>
          )}
          {report.invalidIds.length > 0 && (
            <p className="mt-4 select-text text-sm text-amber-400">
              {t('cleanBetclic.invalid', { positions: report.invalidIds.join(', ') })}
            </p>
          )}
        </Modal>
      )}
    </>
  )
}
