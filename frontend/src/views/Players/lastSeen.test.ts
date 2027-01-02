import { describe, expect, it } from 'vitest'
import { formatLastSeen } from './lastSeen'

const now = new Date(2026, 11, 24, 8, 0)
const utc = (local: string) => new Date(local.replace(' ', 'T')).toISOString().replace('T', ' ').slice(0, 19)
describe('last seen date', () => {
  it('uses the calendar day, not the elapsed hours', () => {
    expect(formatLastSeen(utc('2026-12-24 00:01:00'), 'en', now)?.label).toBe('today')
    expect(formatLastSeen(utc('2026-12-23 23:59:00'), 'en', now)?.label).toBe('yesterday')
    expect(formatLastSeen(utc('2026-12-21 22:30:00'), 'en', now)?.label).toBe('3 days ago')
  })

  it('localizes the relative date and provides the precise timestamp', () => {
    expect(formatLastSeen(utc('2026-12-23 23:59:00'), 'fr', now)?.label).toBe('hier')
    expect(formatLastSeen(utc('2026-12-23 23:59:00'), 'fr', now)?.title).toContain('23:59')
  })

  it('does not invent a date when the history is missing or invalid', () => {
    expect(formatLastSeen(null, 'fr', now)).toBeNull()
    expect(formatLastSeen('invalid', 'en', now)).toBeNull()
  })
})
