export interface CleanZipReport {
  success: true
  path: string
  kept: number
  removed: number
  conflicts: number[]
  invalidIds: number[]
}

type CleanZipResult = CleanZipReport | { cancelled: true } | { error: 'watched' | 'exists' | 'failed' }

function isCount(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0
}

// A rejected Tauri call comes back through the generic bridge as { success: false }.
export function normalizeCleanZipResult(raw: unknown): CleanZipResult {
  if (!raw || typeof raw !== 'object') return { error: 'failed' }
  const value = raw as Record<string, unknown>
  if (value.cancelled === true) return { cancelled: true }
  if (value.error === 'watched' || value.error === 'exists') return { error: value.error }
  const { success, path, kept, removed, conflicts, invalidIds } = value
  if (success === true && typeof path === 'string' && isCount(kept) && isCount(removed)
    && Array.isArray(conflicts) && conflicts.every(isCount)
    && Array.isArray(invalidIds) && invalidIds.every(isCount)) {
    return { success, path, kept, removed, conflicts, invalidIds }
  }
  return { error: 'failed' }
}
