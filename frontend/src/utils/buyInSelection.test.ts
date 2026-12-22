import { describe, expect, it } from 'vitest'
import { buyInParam, selectedBuyIns, toggleBuyIn } from './buyInSelection'

describe('buy-in selection', () => {
  it('keeps saved single-stake values and the all filter compatible', () => {
    expect(buyInParam('all')).toBeNull()
    expect(buyInParam('0.2')).toBe(0.2)
    expect(buyInParam(5)).toBe(5)
  })

  it('toggles amounts independently and resets the last selection to all', () => {
    const first = toggleBuyIn('all', 5)
    expect(buyInParam(first)).toBe(5)
    const both = toggleBuyIn(first, 0.2)
    expect(buyInParam(both)).toEqual([0.2, 5])
    const remaining = toggleBuyIn(both, 5)
    expect(buyInParam(remaining)).toBe(0.2)
    expect(toggleBuyIn(remaining, 0.2)).toBe('all')
  })

  it('normalizes duplicate or invalid saved values', () => {
    expect(selectedBuyIns([5, 0.2, 5, NaN, -1, 0])).toEqual([0.2, 5])
  })
})
