import { expect, it } from 'vitest'
import { canShowHudTab } from './hudNavigation'

it.each(['Linux x86_64', 'Linux aarch64', 'Linux'])('hides HUD navigation on %s', (platform) => {
  expect(canShowHudTab(platform)).toBe(false)
})

it.each(['Win32', 'Win64', 'MacIntel', ''])('keeps HUD navigation unchanged on %s', (platform) => {
  expect(canShowHudTab(platform)).toBe(true)
})
