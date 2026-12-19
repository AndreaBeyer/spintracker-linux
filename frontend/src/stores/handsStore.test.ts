import { expect, it, vi } from 'vitest'
import { useFilterStore } from './filterStore'
import { useHandsStore } from './handsStore'
import { toggleHero } from '@/utils/heroNames'

vi.mock('@/services/ipcService', () => ({
  ipcService: {
    getTournamentHands: async () => ({
      success: true,
      data: [{ id: 'one', room: 'Unibet' }, { id: 'two', room: 'Winamax' }],
    }),
  },
}))

it('only replays the selected room when two accounts share a tournament number', async () => {
  useFilterStore.setState({ heroName: toggleHero(['Alice'], 'Bob') })
  const rows = await useHandsStore.getState().loadTournamentHands('42', 'Winamax')
  expect(rows).toEqual([{ id: 'two', room: 'Winamax' }])
  expect(useHandsStore.getState().tournamentHands).toEqual(rows)
})
