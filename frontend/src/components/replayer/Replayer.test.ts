import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const replay = vi.hoisted(() => ({
  handData: { room: 'TEST', buyIn: 1, date: '2026-01-01', blinds: '10/20', actions: [] } as Record<string, unknown> | null,
  handQueue: ['first', 'second'],
  queueIndex: 0,
  street: 'Preflop',
  players: [],
  board: [],
  pot: 30,
  currentIndex: 0,
  viewMode: 'chips',
  playbackSpeed: 1000,
  showFoldedPlayers: true,
}))

vi.mock('react-i18next', () => ({ useTranslation: () => ({ t: (key: string) => key }) }))
vi.mock('@/stores/replayerStore', () => ({
  useReplayerStore: (select?: (state: typeof replay) => unknown) => select ? select(replay) : replay,
  selectCurrentAction: () => null,
  selectTotalActions: () => 0,
  selectDoneActions: () => 0,
  isRealAction: () => true,
}))

import Replayer from './Replayer'

describe('replayer street placement', () => {
  beforeEach(() => {
    vi.stubGlobal('window', { innerWidth: 1000 })
    replay.handData = { room: 'TEST', buyIn: 1, date: '2026-01-01', blinds: '10/20', actions: [] }
    replay.handQueue = ['first', 'second']
  })

  it.each(['Preflop', 'Flop', 'Turn', 'River', 'Showdown'])('displays %s in the header, outside the table', (street) => {
    replay.street = street
    const html = renderToStaticMarkup(createElement(Replayer))
    const header = html.slice(html.indexOf('<header'), html.indexOf('</header>'))
    const main = html.slice(html.indexOf('<main'), html.indexOf('</main>'))
    expect(header).toContain(`class="street-pill">${street}</div>`)
    expect(main).not.toContain('street-pill')
    expect(main).toContain('pot-panel')
  })

  it('displays the street even when replaying a single hand', () => {
    replay.handQueue = ['first']
    replay.street = 'Flop'
    const html = renderToStaticMarkup(createElement(Replayer))
    expect(html).toContain('class="street-pill">Flop</div>')
    expect(html).not.toContain('class="queue-card"')
  })

  it('does not display a street when no hand is loaded', () => {
    replay.handData = null
    expect(renderToStaticMarkup(createElement(Replayer))).not.toContain('street-pill')
  })
})
