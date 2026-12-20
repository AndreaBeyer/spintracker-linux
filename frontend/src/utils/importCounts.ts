import type { TFunction } from 'i18next'
import type { ImportCounts } from '@/services/ipcService'

export function formatImportCounts(t: TFunction, counts: Partial<ImportCounts>): string {
  const parts = [t('header.import_new', { count: counts.handsImported ?? 0 })]
  if (counts.handsDuplicates) parts.push(t('header.import_duplicates', { count: counts.handsDuplicates }))
  if (counts.handsRejected) parts.push(t('header.import_rejected', { count: counts.handsRejected }))
  return parts.join(' · ')
}
