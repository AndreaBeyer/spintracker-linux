import { describe, expect, it } from 'vitest'
import { dashboardRoi } from './dashboardRoi'

describe('dashboard ROI', () => {
  it('uses the selected net and EV profits over the pooled cost of mixed stakes', () => {
    const roi = dashboardRoi(4 * 0.2 + 5, -0.58, 1.16, 0)
    expect(roi.actual).toBeCloseTo(-0.1)
    expect(roi.theoretical).toBeCloseTo(0.2)
  })

  it('uses EV profit even when the real result is zero', () => {
    expect(dashboardRoi(10, 0, -2, 0)).toEqual({ actual: 0, theoretical: -0.2 })
  })

  it('does not present partial returns or divide by zero', () => {
    const unavailable = { actual: null, theoretical: null }
    expect(dashboardRoi(0, 0, 0, 0)).toEqual(unavailable)
    expect(dashboardRoi(null, 1, 2, 0)).toEqual(unavailable)
    expect(dashboardRoi(10, 1, 2, 1)).toEqual(unavailable)
  })
})
