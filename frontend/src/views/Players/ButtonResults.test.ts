import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { expect, it } from 'vitest'
import i18n from '@/i18n'
import fr from '@/locales/fr/translation.json'
import { ButtonResults } from './ButtonResults'

it('renders only the three percentages for each room', () => {
  const report = { players: { 1: [
    { room: 'First', sample: { opportunities: 642, limps: 4, raises: 238 } },
    { room: 'Second', sample: { opportunities: 4, limps: 0, raises: 1 } },
  ] } }
  const html = renderToStaticMarkup(createElement(ButtonResults, { id: 1, report }))
  expect(html).toContain(i18n.t('players.button_rates', {
    limpRate: '0.62%', raiseRate: '37.07%', foldRate: '62.31%',
  }))
  expect(html).toContain(i18n.t('players.button_rates', {
    limpRate: '0%', raiseRate: '25%', foldRate: '75%',
  }))
  expect(html).toContain('Second')
  expect(html).toContain(fr.players.button_hint)
  expect(html).not.toContain('642')
  expect(html).not.toContain('15–25')
})

it('shows missing percentages rather than zero without any opportunities', () => {
  const html = renderToStaticMarkup(createElement(ButtonResults, { id: 1, report: { players: {} } }))
  expect(html).toContain(i18n.t('players.button_rates', { limpRate: '—', raiseRate: '—', foldRate: '—' }))
  expect(html).not.toContain('0%')
  expect(html).not.toContain('Données insuffisantes')
})
