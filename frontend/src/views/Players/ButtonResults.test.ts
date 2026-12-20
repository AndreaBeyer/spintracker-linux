import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { expect, it } from 'vitest'
import i18n from '@/i18n'
import en from '@/locales/en/translation.json'
import fr from '@/locales/fr/translation.json'
import { ButtonResults } from './ButtonResults'

it('renders separate room samples, percentages and only the positive badge', () => {
  const report = {
    rule: { minBB: 15, maxBB: 25, minimum: 50, percent: 20 },
    players: { 1: [
      { room: 'First', probable: true, sample: { opportunities: 50, limps: 12, raises: 7 } },
      { room: 'Second', probable: false, sample: { opportunities: 50, limps: 5, raises: 7 } },
      { room: 'Third', probable: null, sample: { opportunities: 0, limps: 0, raises: 0 } },
    ] },
  }
  const html = renderToStaticMarkup(createElement(ButtonResults, { id: 1, report })).replace(/\s/g, ' ')
  expect(html).toContain(i18n.t('players.button_counts', {
    total: 50, limps: 12, raises: 7, limpRate: '24 %', raiseRate: '14 %',
  }))
  expect(html.split(fr.players.probable_recreational)).toHaveLength(2)
  expect(html.split(fr.players.insufficient)).toHaveLength(2)
  expect(html).toContain(fr.players.button_empty)
  expect(html).toContain('3-max')
  expect(html).toContain(i18n.t('players.button_hint', { ...report.rule }))
  expect(html).not.toContain(fr.players.is_reg)
  expect(en.players.button_hint).toContain('{{minimum}}')
})
