import { describe, expect, it } from 'vitest'
import { heroNamesOf, heroRoomOf, selectedHeroNames, toggleHero } from './heroNames'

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

describe('hero selection', () => {
  it('adds and removes exact player identities without editing aliases', () => {
    const first = toggleHero([], 'Ace,One')
    const pair = toggleHero(selectedHeroNames(first), 'Ace[Unibet_ab12]')
    const group = toggleHero(selectedHeroNames(pair), "Ace's")
    expect(selectedHeroNames(group)).toEqual(['Ace,One', 'Ace[Unibet_ab12]', "Ace's"])
    expect(heroNamesOf(group, aliases)).toEqual(selectedHeroNames(group))
    expect(toggleHero(selectedHeroNames(group), "Ace's")).toBe(pair)
    expect(toggleHero(selectedHeroNames(pair), 'Ace[Unibet_ab12]')).toBe(first)
    expect(toggleHero(selectedHeroNames(first), 'Ace,One')).toBeNull()
  })

  it('keeps literal JSON names and sends the shared SQL selection format only for groups', () => {
    expect(selectedHeroNames('["Ace"]')).toEqual(['["Ace"]'])
    expect(toggleHero(['Alice'], 'Bob')).toBe('\u001f["Alice","Bob"]')
    expect(selectedHeroNames('\u001f["Alice","Alice"]')).toEqual(['Alice'])
  })
})
