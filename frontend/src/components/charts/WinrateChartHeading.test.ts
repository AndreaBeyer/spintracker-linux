import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { expect, it } from 'vitest'
import i18n from '@/i18n'
import WinrateChartHeading from './WinrateChartHeading'

const active = 'font-semibold text-gray-100'
const inactive = 'font-normal text-gray-500'

it.each([
  ['chips', active, inactive],
  ['euro', inactive, active],
] as const)('emphasizes the heading matching %s mode', (mode, chipTone, euroTone) => {
  const html = renderToStaticMarkup(createElement(WinrateChartHeading, { mode }))
  expect(html).toContain(`<span class="${chipTone}">${i18n.t('dashboard.chip_evolution')}</span>`)
  expect(html).toContain(`<span class="${euroTone}">${i18n.t('dashboard.profit_ev')}</span>`)
})

it('highlights chips when no chart mode is available', () => {
  const html = renderToStaticMarkup(createElement(WinrateChartHeading))
  expect(html).toContain(`<span class="${active}">${i18n.t('dashboard.chip_evolution')}</span>`)
})
