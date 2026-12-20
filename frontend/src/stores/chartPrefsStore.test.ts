import { expect, it } from 'vitest'
import { restoreAxes } from './chartPrefsStore'

it('defaults only the chips chart to numbered hands', () => {
  expect(restoreAxes({})).toEqual({ chipAxis: 'hands', xAxis: 'date' })
})

it.each(['date', 'tournaments'] as const)('keeps the previous shared %s preference', (xAxis) => {
  expect(restoreAxes({ xAxis })).toEqual({ chipAxis: xAxis, xAxis })
  expect(restoreAxes({ xAxis, chipAxis: 'hands' })).toEqual({ chipAxis: 'hands', xAxis })
})
