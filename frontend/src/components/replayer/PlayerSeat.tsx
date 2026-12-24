import clsx from 'clsx'
import { useTranslation } from 'react-i18next'
import type { Json } from '@/services/ipcService'
import { isRealAction, selectCurrentAction, useReplayerStore } from '@/stores/replayerStore'
import { displayPlayerName } from '@/utils/playerName'
import { actionBubbleLabel } from '@/utils/replayerActionLabel'
import Card from './Card'
import { formatReplayValue, parseBigBlind } from './format'

export interface SeatLayout {
  x: string
  y: string
  transform: string
  actionClass?: string
  betClass?: string
}

const ACTION_COLOR_CLASS: Record<string, string> = {
  Fold: 'action-fold',
  Check: 'action-check',
  Call: 'action-call',
  Bet: 'action-bet',
  Raise: 'action-raise',
  AllIn: 'action-allin',
  PostSB: 'action-blind',
  PostBB: 'action-blind',
}
const CARD_DEAL_STAGGER_MS = 150

function positionLabel(position: string | undefined): string {
  const pos = position || ''
  if (pos.includes('BTN')) return 'BTN'
  if (pos.includes('SB')) return 'SB'
  if (pos.includes('BB')) return 'BB'
  return pos || '-'
}

export default function PlayerSeat({ player, seat }: { player: Json; seat: SeatLayout }) {
  const { t } = useTranslation()
  const viewMode = useReplayerStore((s) => s.viewMode)
  const showFoldedPlayers = useReplayerStore((s) => s.showFoldedPlayers)
  const showKnownCards = useReplayerStore((s) => s.showKnownCards)
  const blinds = useReplayerStore((s) => s.handData?.blinds)
  const action = useReplayerStore(selectCurrentAction)

  const bbValue = parseBigBlind(blinds)
  const format = (value: number) => formatReplayValue(value, viewMode, bbValue)
  const unitLabel = viewMode === 'bb' ? 'bb' : 'chips'
  // Seats show their unit beside the stack; the bubble has no such column, so it carries the unit itself.
  const formatBubbleAmount = (value: number) => (viewMode === 'bb' && bbValue > 0 ? `${format(value)} BB` : format(value))

  // Only actual hole cards already stored in the recorded hand are eligible for reveal.
  const recorded = typeof player.cards === 'string' ? player.cards : ''
  const cards = [0, 2].map((offset) => {
    const card = recorded.slice(offset, offset + 2)
    return /^[2-9TJQKA][cdhs]$/i.test(card) ? card[0].toUpperCase() + card[1].toLowerCase() : null
  })
  const revealCards = player.isHero || player.showCards || showKnownCards
  const showCardRow = !player.isFolded || (showKnownCards && cards.some(Boolean))

  const actionText =
    action && action.playerName === player.name && isRealAction(action) ? actionBubbleLabel(action, formatBubbleAmount, t) : null
  const actionColor = action && action.playerName === player.name ? ACTION_COLOR_CLASS[action.type] ?? '' : ''

  return (
    <div
      className={clsx('player-seat', player.isFolded && 'is-folded', player.isAllIn && 'is-allin', player.isActive && 'is-active', !showFoldedPlayers && player.isFolded && 'hidden-folded')}
      style={{ left: seat.x, top: seat.y, transform: seat.transform }}
    >
      {player.isFolded && <div className="fold-badge">FOLD</div>}
      {player.isAllIn && <div className="allin-badge">ALL-IN</div>}

      {actionText && <div className={clsx('action-bubble', seat.actionClass, actionColor)}>{actionText}</div>}

      <div className={clsx('cards-row', !showCardRow && 'invisible')}>
        {showCardRow && cards.map((card, index) => (
          revealCards && card
            ? <Card key={`${player.name}-${index}-${card}`} card={card} size="seat" className="card-deal" style={{ animationDelay: `${index * CARD_DEAL_STAGGER_MS}ms` }} />
            : <Card key={`${player.name}-${index}-hidden`} hidden size="seat" className="card-deal" />
        ))}
      </div>

      <div className="seat-panel">
        <div className="seat-topline">
          <span className="position-chip">{positionLabel(player.position)}</span>
          {player.position?.includes('BTN') && <span className="dealer-button">D</span>}
        </div>
        <div className="player-name" title={player.name}>{displayPlayerName(player.name)}</div>
        <div className="stack-line">
          <span className="stack-value">{format(player.currentStack)}</span>
          <span className="stack-unit">{unitLabel}</span>
        </div>
      </div>

      {player.bet > 0 && (
        <div className={clsx('bet-pill', seat.betClass)}>
          <span className="bet-dot" />
          <span>{format(player.bet)}</span>
        </div>
      )}
    </div>
  )
}
