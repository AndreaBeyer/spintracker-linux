import { expect, it } from 'vitest'
import { selectedTableCounts, toggleTableCount } from './tableSelection'

it('toggles independent table counts and restores all when the last is removed', () => {
  const first = toggleTableCount(null, 1)
  expect(first).toBe(1)
  const both = toggleTableCount(first, 6)
  expect(selectedTableCounts(both)).toEqual([1, 6])
  const remaining = toggleTableCount(both, 1)
  expect(remaining).toBe(6)
  expect(toggleTableCount(remaining, 6)).toBeNull()
})

it('removes duplicates and invalid counts while retaining the 6+ bucket', () => {
  expect(selectedTableCounts([6, 2, 0, 7, 2, NaN])).toEqual([2, 6])
  expect(selectedTableCounts(null)).toEqual([])
})
