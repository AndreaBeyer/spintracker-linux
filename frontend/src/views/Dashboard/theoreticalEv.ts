import { expectedProfitPerSpin, winRateFromChipEv, type MultiplierWeight } from '@/utils/varianceSimulator'
import { MULTIPLIER_PRESETS } from '../VarianceSimulator/multiplierPresets'

interface Group {
  room: string
  name: string
  buy_in: number
  spins: number
  chips: number
}

// https://kairospin.fr/guide/spin-rush-betclic — the same table applies through €100.
const spinRushStakes = new Set([0.2, 0.5, 1, 2, 5, 10, 20, 50, 100])
const spinRush = MULTIPLIER_PRESETS.betclic.map(({ multiplier, weight }) => ({
  multiplier: Number(multiplier), weight: Number(weight),
}))
const spinRush200 = frequencies({ 2: 479337, 3: 345442, 4: 130000, 5: 40000, 10: 5000, 50: 200, 500: 20, 5000: 1 })

// https://kairospin.fr/guide/expresso-winamax — draws per ten million games.
const expresso5 = frequencies({
  2: 5248697, 3: 3334202, 4: 900000, 5: 400000, 10: 100000, 20: 15000, 100: 2000, 1000: 100, 200000: 1,
})

function frequencies(counts: Record<number, number>): MultiplierWeight[] {
  return Object.entries(counts).map(([multiplier, weight]) => ({ multiplier: Number(multiplier), weight }))
}

function groupProfit({ room, name, buy_in: stake, spins, chips }: Group): number | null {
  const format = name.trim().toLowerCase()
  const site = room.trim().toLowerCase()
  const cev = chips / spins
  if (site === 'winamax' && stake === 5 && (format === 'expresso' || format === 'expresso nitro')) {
    const stack = format === 'expresso nitro' ? 300 : 500
    return expectedProfitPerSpin(winRateFromChipEv(cev, stack), expresso5, 'winamax')
  }
  if (site === 'betclic' || site === 'betclic.fr') {
    const match = /^spin & rush(?:\s+(\d+(?:[.,]\d+)?)\s*€)?$/.exec(format)
    if (!match || (match[1] && Number(match[1].replace(',', '.')) !== stake)) return null
    const table = stake === 200 ? spinRush200 : spinRushStakes.has(stake) ? spinRush : null
    if (table) return expectedProfitPerSpin(winRateFromChipEv(cev), table, 'betclic')
  }
  return null
}

export function theoreticalEv(groups?: Group[] | null): number | null {
  let total = 0
  let spins = 0
  for (const group of groups ?? []) {
    if (group.spins <= 0 || !Number.isFinite(group.chips)) return null
    const roi = groupProfit(group)
    if (roi === null) return null
    total += roi * group.buy_in * group.spins
    spins += group.spins
  }
  return spins ? total / spins : null
}
