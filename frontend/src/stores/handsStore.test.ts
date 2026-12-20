import { expect, it, vi } from 'vitest'
import { useFilterStore } from './filterStore'
import { useHandsStore } from './handsStore'
import { toggleHero } from '@/utils/heroNames'

const getTournaments = vi.fn()

vi.mock('@/services/ipcService', () => ({
  ipcService: {
    getTournaments: (...args: unknown[]) => getTournaments(...args),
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

it.each([2, 5, 100])('opens ×%i Spins on page one and removes only the multiplier', async (multiplier) => {
  const heroName = toggleHero(['Alice'], 'Bob')
  const session = { session_date: '2026-03-01 10:00:00', session_end: '2026-03-01 11:00:00' }
  useFilterStore.setState({ heroName, dateRange: 'session', selectedSession: session, buyIn: '5', simultaneousTables: 6 })
  getTournaments.mockResolvedValue({ success: true, data: { tournaments: [], total: 0 } })
  useHandsStore.setState({
    viewMode: 'hands',
    currentPage: 4,
    filters: { ...useHandsStore.getState().filters, result: 'lost' },
  })
  const history = useHandsStore.getState()
  history.showMultiplier(multiplier)
  await history.loadData()
  const scope = { heroName, dateFrom: session.session_date, dateTo: session.session_end, buyIn: 5, simultaneousTables: 6 }
  expect(getTournaments).toHaveBeenLastCalledWith(expect.objectContaining({ ...scope, page: 1, multiplier, result: null }))
  history.setFilters({ result: 'won' })
  history.setFilters({ multiplier: null })
  expect(getTournaments).toHaveBeenLastCalledWith(expect.objectContaining({ ...scope, multiplier: null, result: 'won' }))
})
