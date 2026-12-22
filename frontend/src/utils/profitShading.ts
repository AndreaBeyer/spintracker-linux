import { graphic, type CustomSeriesOption, type LineSeriesOption } from 'echarts'
import type { ChartLineKey, ChartPoint } from './chartPoints'

export function singleProfitArea(key: ChartLineKey, shadeGap: boolean): LineSeriesOption['areaStyle'] {
  if (shadeGap || (key !== 'euroProfit' && key !== 'euroEvProfit')) return undefined
  const rgb = key === 'euroProfit' ? '16, 185, 129' : '234, 179, 8'
  const opacity = key === 'euroProfit' ? 0.3 : 0.18
  return {
    color: new graphic.LinearGradient(0, 0, 0, 1, [
      { offset: 0, color: `rgba(${rgb}, ${opacity})` },
      { offset: 1, color: `rgba(${rgb}, 0)` },
    ]),
  }
}

type Point = [number, number]
type Segment = { net: [Point, Point]; ev: [Point, Point]; top: 'net' | 'ev' }

export function splitProfitSegment(net: [Point, Point], ev: [Point, Point]): Segment[] {
  // Canvas y increases downwards.
  const start = ev[0][1] - net[0][1]
  const end = ev[1][1] - net[1][1]
  if (!start && !end) return [{ net, ev, top: 'ev' }]
  if (start * end >= 0) return [{ net, ev, top: (start || end) > 0 ? 'net' : 'ev' }]
  const fraction = start / (start - end)
  const crossing: Point = [
    net[0][0] + (net[1][0] - net[0][0]) * fraction,
    net[0][1] + (net[1][1] - net[0][1]) * fraction,
  ]
  return [
    { net: [net[0], crossing], ev: [ev[0], crossing], top: start > 0 ? 'net' : 'ev' },
    { net: [crossing, net[1]], ev: [crossing, ev[1]], top: end > 0 ? 'net' : 'ev' },
  ]
}

export function profitShading(
  points: Pick<ChartPoint, 'euroProfit' | 'euroEvProfit'>[],
  colors: { net: string; ev: string },
): CustomSeriesOption {
  const values = points.slice(1).flatMap((point, index) => {
    const previous = points[index]
    const y = [previous.euroProfit, previous.euroEvProfit, point.euroProfit, point.euroEvProfit]
    return y.every(Number.isFinite) ? [[index, index + 1, ...y]] : []
  })
  return {
    id: 'profit-shading',
    type: 'custom',
    data: values,
    encode: { x: [0, 1], y: [2, 3, 4, 5], tooltip: [] },
    clip: true,
    silent: true,
    z: 1,
    tooltip: { show: false, trigger: 'none' },
    renderItem: (params, api) => {
      const grid = params.coordSys
      if (grid.type !== 'cartesian2d' || !('y' in grid) || !('height' in grid)) return
      const { y, height } = grid
      if (typeof y !== 'number' || typeof height !== 'number') return
      const bottom = y + height
      const coord = (x: number, value: number) => api.coord([api.value(x), api.value(value)]) as Point
      const segments = splitProfitSegment([coord(0, 2), coord(1, 4)], [coord(0, 3), coord(1, 5)])
      return {
        type: 'group',
        children: segments.flatMap(({ net, ev, top }) => {
          const upper = top === 'net' ? net : ev
          const lower = top === 'net' ? ev : net
          const lowerColor = colors[top === 'net' ? 'ev' : 'net']
          const yellowBand = new graphic.LinearGradient(0, 0, 0, 1, [
            { offset: 0, color: colors.ev + '1f' },
            { offset: 1, color: colors.ev + '06' },
          ])
          const polygon = (points: Point[], fill: string | graphic.LinearGradient, opacity: number) => ({
            type: 'polygon' as const,
            shape: { points },
            style: { fill, opacity },
          })
          return [
            polygon([lower[0], lower[1], [lower[1][0], bottom], [lower[0][0], bottom]],
              new graphic.LinearGradient(0, y, 0, bottom, [
                { offset: 0, color: lowerColor + (top === 'net' ? '20' : '38') },
                { offset: 1, color: lowerColor + '00' },
              ], true), 1),
            polygon([upper[0], upper[1], lower[1], lower[0]],
              top === 'ev' ? yellowBand : colors.net, top === 'ev' ? 1 : 0.19),
          ]
        }),
      }
    },
  }
}
