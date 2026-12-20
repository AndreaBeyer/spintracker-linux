import { describe, expect, it } from 'vitest'
import { chartPosition, chartView, perTournament, type ChartPoint } from './chartPoints'

/** A cumulative point where every line holds the same value, enough to follow the sums. */
const point = (tournament: number, cumulative: number, label = `t${tournament}`): ChartPoint => ({
  label,
  tournament,
  chipsWon: cumulative,
  netExpected: cumulative,
  wonWithShowdown: cumulative,
  wonWithoutShowdown: cumulative,
  euroProfit: cumulative,
  euroEvProfit: cumulative / 2,
})

describe('perTournament', () => {
  it('keeps one point per tournament with the running total', () => {
    const points = [point(1, 10), point(1, 30), point(2, 20), point(3, 50)]
    expect(perTournament(points).map((p) => [p.tournament, p.chipsWon])).toEqual([[1, 30], [2, 20], [3, 50]])
  })

  it('credits interleaved hands to their own tournament', () => {
    // Tournament 1 wins 10 then 5, tournament 2 loses 20 while 1 is still running.
    const points = [point(1, 10), point(2, -10), point(1, -5)]
    const result = perTournament(points)
    expect(result.map((p) => p.euroProfit)).toEqual([15, -5])
    expect(result.map((p) => p.euroEvProfit)).toEqual([7.5, -2.5])
  })

  it('labels each tournament with the date of its first hand', () => {
    const points = [point(1, 1, 'day 1'), point(2, 2, 'day 2'), point(1, 3, 'day 3')]
    expect(perTournament(points).map((p) => p.label)).toEqual(['day 1', 'day 2'])
  })

  it('counts hands without a tournament number with the first tournament', () => {
    expect(perTournament([point(0, 5), point(1, 8)]).map((p) => [p.tournament, p.chipsWon])).toEqual([[1, 8]])
  })

  it('returns nothing for no points', () => {
    expect(perTournament([])).toEqual([])
  })
})

it('uses all positions for euros and keeps the selected seat for chips', () => {
  expect(chartPosition('euro', 'HU_BB')).toBe('all')
  expect(chartPosition('chips', 'HU_BB')).toBe('HU_BB')
  expect(chartPosition('chips', 'all')).toBe('all')
})

it('numbers filtered hands with identical timestamps and preserves every cumulative result', () => {
  const data = [point(1, 12.5, '09:00'), point(2, -7, '09:00'), point(1, 4.25, '09:01')]
  const hands = chartView(data, 'hands')
  expect(hands.categories).toEqual(['1', '2', '3'])
  expect(hands.points.map((p) => p.netExpected)).toEqual([12.5, -7, 4.25])
  expect(chartView(data.slice(1), 'hands').categories).toEqual(['1', '2'])
  for (const axis of ['hands', 'date', 'tournaments'] as const) {
    const { points } = chartView(data, axis)
    expect(points[points.length - 1]).toMatchObject({
      chipsWon: 4.25, netExpected: 4.25, wonWithShowdown: 4.25, wonWithoutShowdown: 4.25,
    })
  }
})
