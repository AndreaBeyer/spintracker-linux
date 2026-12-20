import { expect, test } from 'vitest'
import { formatActionTimeline } from './actionClipboard'

test('copies the entire timeline in order, preserving forced posts and voluntary shoves', () => {
  expect(formatActionTimeline([
    { street: 'preflop', description: 'SB: Posts SB 5 and is all-in' },
    { street: 'preflop', description: 'BTN: Raises to 530 and is all-in' },
    { street: 'river', description: 'River: 8s' },
  ])).toBe('preflop · SB: Posts SB 5 and is all-in\npreflop · BTN: Raises to 530 and is all-in\nriver · River: 8s')
})
