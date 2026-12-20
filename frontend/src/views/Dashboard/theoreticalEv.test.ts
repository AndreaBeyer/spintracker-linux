import { describe, expect, it } from 'vitest'
import { theoreticalEv } from './theoreticalEv'

const rush = { room: 'Betclic.fr', name: 'Spin & Rush 0,20€', buy_in: 0.2, spins: 4, chips: 0 }
const expresso = { room: 'Winamax', name: 'Expresso', buy_in: 5, spins: 1, chips: 0 }

describe('theoretical net EV per Spin', () => {
  it('deducts the entry fee once and weights stakes by games', () => {
    expect(theoreticalEv([rush])).toBeCloseTo(-0.014, 8)
    expect(theoreticalEv([rush, expresso])).toBeCloseTo((-0.014 * 4 - 0.35) / 5, 8)
  })

  it('uses the average adjusted chips and includes shared prizes', () => {
    // At 100% wins the winner gives up 25% of the 0.025 BI from shared pools.
    expect(theoreticalEv([{ ...rush, chips: 4000 }])).toBeCloseTo(0.2 * (2.79 - 0.025 * 0.25 - 1), 8)
    expect(theoreticalEv([{ ...rush, chips: 240 }])).toEqual(theoreticalEv([{ ...rush, spins: 1, chips: 60 }]))
  })

  it('uses different starting stacks for Expresso and Nitro', () => {
    const nitro = { ...expresso, name: 'Expresso Nitro', chips: 60 }
    expect(theoreticalEv([nitro])).toBeCloseTo(theoreticalEv([{ ...expresso, chips: 100 }])!, 8)
  })

  it('rejects empty or partially unsupported selections', () => {
    expect(theoreticalEv([])).toBeNull()
    expect(theoreticalEv([rush, { ...expresso, buy_in: 3 }])).toBeNull()
    expect(theoreticalEv([rush, { ...rush, name: 'Unknown' }])).toBeNull()
    expect(theoreticalEv([rush, { ...rush, room: 'Unknown' }])).toBeNull()
  })
})
