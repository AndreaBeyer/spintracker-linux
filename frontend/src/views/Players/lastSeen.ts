import { parseUtcTimestamp } from '@/utils/formatters'

const DAY_MS = 24 * 60 * 60 * 1000

// Use local calendar days rather than elapsed 24-hour intervals, including across DST changes.
const calendarDay = (date: Date) => Date.UTC(date.getFullYear(), date.getMonth(), date.getDate())

export function formatLastSeen(value: unknown, locale: string, now = new Date()): { label: string; title: string } | null {
  if (typeof value !== 'string' || !value) return null
  const date = parseUtcTimestamp(value)
  if (!Number.isFinite(date.getTime())) return null

  const days = (calendarDay(date) - calendarDay(now)) / DAY_MS
  const title = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(date)
  const label = days > 0
    ? new Intl.DateTimeFormat(locale, { dateStyle: 'medium' }).format(date)
    : new Intl.RelativeTimeFormat(locale, { numeric: 'auto' }).format(days, 'day')
  return { label, title }
}
