export interface ArchiveProgress {
  current: number
  total: number
  file: string
}

export interface ArchiveReport {
  days: string[]
  archived: number
  renamed: number
  trashed: number
  imported: number
  duplicates: number
  alreadyImported: number
  issues: [string, string][]
}

export type ArchiveResult = { report: ArchiveReport } | { error: string }

export function normalizeArchiveResult(raw: unknown): ArchiveResult {
  const failure = { error: 'unavailable' }
  if (!raw || typeof raw !== 'object') return failure
  if ('error' in raw && typeof raw.error === 'string') return { error: raw.error }
  if (!('report' in raw) || !raw.report || typeof raw.report !== 'object') return failure
  const report = raw.report as ArchiveReport
  const counts = [report.archived, report.renamed, report.trashed, report.imported, report.duplicates, report.alreadyImported]
  if (!counts.every(n => Number.isSafeInteger(n) && n >= 0)
    || !Array.isArray(report.days) || !report.days.every(day => typeof day === 'string')
    || !Array.isArray(report.issues) || !report.issues.every(pair => Array.isArray(pair)
      && pair.length === 2 && pair.every(item => typeof item === 'string'))) return failure
  return { report }
}
