import { describe, expect, it } from 'vitest'
import { createHudModel } from './hudModel'

describe('general analysis', () => {
  it('keeps the 3-max total, seats and heads-up samples in header order', () => {
    const seats = ['three_way', 'btn', 'sb_3w', 'bb_3w', 'sb_hu', 'bb_hu']
    const samples = Object.fromEntries(seats.map(key => [key, { hands: [key] }]))
    const model = createHudModel({
      preflop: [{ stat: 'VPIP', three_way: 20, btn: 10, sb_3w: 30, bb_3w: 20, sb_hu: 70, bb_hu: 40, samples }],
      pushFold: [{ position: '3W SB', open_shove_sample: { num: 1, den: 4 } }]
    })
    expect(model.generalPreflopRows[0].values).toEqual(
      [20, 10, 30, 20, 70, 40].map((value, i) => ({ value, sample: samples[seats[i]] }))
    )
    expect(model.generalPreflopRows[2].values.map((cell: { value?: number }) => cell.value))
      .toEqual([25, undefined, 25, undefined, undefined, undefined])
  })

  it('shows aggregate postflop and showdown values only once', () => {
    const model = createHudModel({})
    for (const row of [...model.generalPostflopRows, ...model.generalShowdownRows]) {
      expect(row.values).toHaveLength(1)
    }
  })
})
