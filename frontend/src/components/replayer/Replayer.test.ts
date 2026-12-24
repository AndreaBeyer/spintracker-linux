import { createElement } from 'react'
import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { renderToStaticMarkup } from 'react-dom/server'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const replay = vi.hoisted(() => ({
  handData: { room: 'TEST', buyIn: 1, date: '2026-01-01', blinds: '10/20', actions: [] } as Record<string, unknown> | null,
  handQueue: ['first', 'second'],
  queueIndex: 0,
  street: 'Preflop',
  players: [] as Array<Record<string, unknown>>,
  board: [] as string[],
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
    replay.players = []
    replay.board = []
  })

  it.each(['Preflop', 'Flop', 'Turn', 'River', 'Showdown'])('displays %s in the header, outside the table', (street) => {
    replay.street = street
    const html = renderToStaticMarkup(createElement(Replayer))
    const header = html.slice(html.indexOf('<header'), html.indexOf('</header>'))
    const main = html.slice(html.indexOf('<main'), html.indexOf('</main>'))
    expect(header).toContain(`class="street-pill">${street}</div>`)
    expect(main).not.toContain('street-pill')
    expect(header).toContain('pot-panel-header')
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

describe('replayer seat visibility fixture', () => {
  it.each([2, 3, 6])('renders every stack for %i seats, with and without the action log', (count) => {
    replay.handData = { room: 'TEST', buyIn: 1, date: '2026-01-01', blinds: '10/20', actions: [] }
    replay.handQueue = ['first', 'second']
    replay.street = 'River'
    replay.board = ['As', '2h', '3c', '4d', '5s']
    replay.players = Array.from({ length: count }, (_, index) => ({
      name: `TestPlayer${index + 1}`,
      position: index === 0 ? 'BB' : index === 1 ? 'BTN' : 'SB',
      isHero: index === 0,
      showCards: true,
      cards: 'KhQd',
      currentStack: 500,
      bet: 20,
      isFolded: false,
      isAllIn: index === 0,
    }))
    for (const withLog of [false, true]) {
      vi.stubGlobal('window', { innerWidth: withLog ? 1280 : 1000 })
      const html = renderToStaticMarkup(createElement(Replayer))
      expect(html.match(/class="stack-value"/g)).toHaveLength(count)
      expect(html.match(/class="seat-panel"/g)).toHaveLength(count)
      expect(html).toContain(count === 3 ? 'class="pot-panel"' : 'class="pot-panel pot-panel-header"')
      // Optional local browser fixture for checking geometry at different viewport sizes.
      const dir = process.env.SPINTRACKER_REPLAYER_LAYOUT_FIXTURES
      if (dir) writeFileSync(join(dir, `replayer-${count}-${withLog ? 'log' : 'table'}.html`), html)
    }
  })
})
