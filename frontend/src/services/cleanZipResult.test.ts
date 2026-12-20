import { describe, expect, it } from 'vitest'
import { normalizeCleanZipResult } from './cleanZipResult'

describe('ZIP cleanup response', () => {
  const report = { success: true, path: '/tmp/clean.zip', kept: 5, removed: 2, conflicts: [1], invalidIds: [] }

  it('treats a bridge rejection as a visible failure instead of a report', () => {
    expect(normalizeCleanZipResult({ success: false, message: 'Command not allowed' })).toEqual({ error: 'failed' })
  })

  it('rejects an incomplete report before the component can render it', () => {
    expect(normalizeCleanZipResult({ ...report, conflicts: undefined })).toEqual({ error: 'failed' })
  })

  it('preserves a complete report, cancellation, and known errors', () => {
    for (const result of [report, { cancelled: true }, { error: 'exists' }, { error: 'watched' }]) {
      expect(normalizeCleanZipResult(result)).toEqual(result)
    }
  })
})
