import { describe, expect, it } from 'vitest'
import { parseUtcTimestamp } from './formatters'
import { toIsoDay } from './exportFilter'

describe('UTC hand timestamp presentation', () => {
  it('interprets the canonical timestamp as UTC and shows the local calendar day', () => {
    const instant = new Date('2027-01-01T23:13:20Z')
    for (const raw of ['2027-01-01 23:13:20', '2027-01-01T23:13:20', '2027-01-01T23:13:20Z', '2027-01-01 23:13:20 (UTC)']) {
      const actual = parseUtcTimestamp(raw)
      expect(actual.getTime()).toBe(instant.getTime())
      expect(toIsoDay(actual)).toBe(toIsoDay(instant))
    }
    if (Intl.DateTimeFormat().resolvedOptions().timeZone === 'Europe/Paris') {
      expect(toIsoDay(parseUtcTimestamp('2027-01-01 23:13:20'))).toBe('2027-01-02')
      expect(toIsoDay(parseUtcTimestamp('2027-07-01 22:13:20'))).toBe('2027-07-02')
    }
  })
})
