import { init } from 'echarts'
import { describe, expect, it } from 'vitest'
import { profitShading, singleProfitArea, splitProfitSegment } from './profitShading'

const colors = { net: '#3fd49a', ev: '#eab308' }

describe('profit shading', () => {
  it.each([
    ['euroProfit', 'rgb(16,185,129)', 0.3],
    ['euroEvProfit', 'rgb(234,179,8)', 0.18],
  ] as const)('renders a soft gradient for %s alone', (key, color, opacity) => {
    const chart = init(null, null, { renderer: 'svg', ssr: true, width: 640, height: 360 })
    try {
      chart.setOption({
        animation: false,
        xAxis: { type: 'category', data: ['a', 'b', 'c'] },
        yAxis: { type: 'value' },
        series: [{ type: 'line', data: [1, 2, 4], areaStyle: singleProfitArea(key, false) }],
      })
      const svg = chart.renderToSVGString()
      expect(svg.replaceAll(' ', '')).toContain(`stop-color="${color}"stop-opacity="${opacity}"`)
      expect(svg.replaceAll(' ', '')).toContain(`stop-color="${color}"stop-opacity="0"`)
    } finally {
      chart.dispose()
    }
  })

  it('does not add single-line areas to the shared shading or chip curves', () => {
    expect(singleProfitArea('euroProfit', true)).toBeUndefined()
    expect(singleProfitArea('euroEvProfit', true)).toBeUndefined()
    expect(singleProfitArea('chipsWon', false)).toBeUndefined()
    expect(singleProfitArea('netExpected', false)).toBeUndefined()
  })

  it('switches both shaded regions at the exact intersection', () => {
    const parts = splitProfitSegment([[0, 30], [40, 10]], [[0, 10], [40, 20]])
    expect(parts.map(({ top }) => top)).toEqual(['ev', 'net'])
    expect(parts[0].net[1][0]).toBeCloseTo(80 / 3)
    expect(parts[0].net[1]).toEqual(parts[0].ev[1])
    expect(parts[0].net[1]).toEqual(parts[1].net[0])
  })

  it('preserves the winning color when the lines meet at a sample', () => {
    expect(splitProfitSegment([[0, 20], [30, 0]], [[0, 20], [30, 10]])[0].top).toBe('net')
    expect(splitProfitSegment([[0, 20], [30, 30]], [[0, 20], [30, 10]])[0].top).toBe('ev')
  })

  it('draws both colors with ECharts and keeps valid area after zooming', () => {
    const chart = init(null, null, { renderer: 'svg', ssr: true, width: 640, height: 360 })
    try {
      chart.setOption({
        animation: false,
        xAxis: { type: 'category', boundaryGap: false, data: ['a', 'b', 'c'] },
        yAxis: { type: 'value' },
        dataZoom: [{ type: 'inside', startValue: 1, endValue: 2 }],
        series: [
          { type: 'line', data: [1, 0, 4], itemStyle: {color: colors.net} },
          { type: 'line', data: [2, 4, 1], itemStyle: {color: colors.ev} },
          profitShading([{ euroProfit: 1, euroEvProfit: 2 }, { euroProfit: 0, euroEvProfit: 4 },
            { euroProfit: 4, euroEvProfit: 1 }], colors),
        ],
      })
      const svg = chart.renderToSVGString()
      expect(svg).toContain(`fill="${colors.net}" fill-opacity="0.19"`)
      expect(svg).not.toContain(`fill="${colors.ev}" fill-opacity="0.19"`)
      expect(svg).toContain(`stop-color="${colors.ev}1f"`)
      expect(svg).toContain(`stop-color="${colors.ev}06"`)
      expect(svg).toContain(`stop-color="${colors.ev}20"`)
      expect(svg).toContain(`stop-color="${colors.net}38"`)
      expect(svg).not.toContain('NaN')
    } finally {
      chart.dispose()
    }
  })
})
