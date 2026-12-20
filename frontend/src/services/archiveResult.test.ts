import { describe, expect, it } from 'vitest'
import { normalizeArchiveResult } from './archiveResult'

describe('daily Betclic archive report', () => {
  const report = {
    days: ['2026-01-03'], archived: 2, renamed: 1, trashed: 0, imported: 1, duplicates: 3, alreadyImported: 1,
    issues: [['input.zip', 'conflict']],
  }

  it('keeps verified counts and recovery warnings', () => {
    expect(normalizeArchiveResult({ success: true, report })).toEqual({ report })
    expect(normalizeArchiveResult({ error: 'inputMissing' })).toEqual({ error: 'inputMissing' })
  })

  it('handles bridge failures and incomplete reports without throwing', () => {
    for (const raw of [null, { success: false }, { report: {} }, { report: { ...report, issues: [null] } }]) {
      expect(normalizeArchiveResult(raw)).toEqual({ error: 'unavailable' })
    }
  })
})
