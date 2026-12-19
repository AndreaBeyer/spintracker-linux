import { describe, expect, it } from 'vitest'
import { heroNamesOf, heroRoomOf } from './heroNames'

const aliases = [{ id: 1, name: 'Me', players: [{ name: 'hero_w' }, { name: 'Hero_U' }] }, { id: 2, name: 'Other', players: [{ name: 'x' }] }]

describe('heroNamesOf', () => {
  it('is empty without a hero', () => {
    expect(heroNamesOf(null, aliases)).toEqual([])
    expect(heroNamesOf('  ', aliases)).toEqual([])
  })

  it('adds the players of the alias the hero belongs to', () => {
    expect(heroNamesOf('hero_w', aliases).sort()).toEqual(['Hero_U', 'hero_w'])
  })

  it('accepts the alias name as the hero', () => {
    expect(heroNamesOf('Me', aliases).sort()).toEqual(['Hero_U', 'Me', 'hero_w'])
  })

  it('keeps a hero that has no alias', () => {
    expect(heroNamesOf('solo', aliases)).toEqual(['solo'])
  })
})

describe('heroRoomOf', () => {
  const players = [{ name: 'Hero', room: 'Winamax' }, { name: 'Hero[Unibet_ab12]', room: 'Unibet' }]

  it('uses the full player identity even when display names match', () => {
    expect(heroRoomOf('Hero', players)).toBe('Winamax')
    expect(heroRoomOf('Hero[Unibet_ab12]', players)).toBe('Unibet')
  })

  it('shows a room only when all alias members share it', () => {
    expect(heroRoomOf('Group', [], [players[0], { name: 'Other', room: 'Winamax' }])).toBe('Winamax')
    expect(heroRoomOf('Group', [], players)).toBeNull()
    expect(heroRoomOf('Group', [], [])).toBeNull()
  })

  it('handles a missing hero or a player list that is still loading', () => {
    expect(heroRoomOf(null, players)).toBeNull()
    expect(heroRoomOf('Hero', [])).toBeNull()
  })
})
