export type ChartMode = 'chips' | 'euro'

// Euro results belong to whole tournaments, regardless of the seat used in the chips view.
export function chartPosition(mode: ChartMode, chipPosition: string): string {
  return mode === 'euro' ? 'all' : chipPosition
}

export type ChartLineKey = 'chipsWon' | 'netExpected' | 'wonWithShowdown' | 'wonWithoutShowdown' | 'euroProfit' | 'euroEvProfit'

export const CHART_LINE_KEYS: ChartLineKey[] = ['chipsWon', 'netExpected', 'wonWithShowdown', 'wonWithoutShowdown', 'euroProfit', 'euroEvProfit']

/** One point of the cumulative results chart. */
export interface ChartPoint extends Record<ChartLineKey, number> {
  label: string
  /** Play-order number of the point's tournament, 0 when the backend did not send it. */
  tournament: number
}

/**
 * Collapses per-hand cumulative points into one point per tournament, in play order.
 *
 * Tables overlap, so hands of several tournaments interleave: the cumulative value at a
 * tournament's last hand also holds hands of others still running. Each hand's own result is
 * therefore added to its tournament, and the tournaments are then summed in order.
 */
export function perTournament(points: ChartPoint[]): ChartPoint[] {
  const results = new Map<number, ChartPoint>()
  let previous: ChartPoint | null = null
  for (const point of points) {
    // Hands seen before the first tournament id only come from incomplete data: count them with the first.
    const tournament = Math.max(1, point.tournament)
    let result = results.get(tournament)
    if (!result) {
      result = { label: point.label, tournament, chipsWon: 0, netExpected: 0, wonWithShowdown: 0, wonWithoutShowdown: 0, euroProfit: 0, euroEvProfit: 0 }
      results.set(tournament, result)
    }
    for (const key of CHART_LINE_KEYS) result[key] += point[key] - (previous?.[key] ?? 0)
    previous = point
  }

  const running: Record<ChartLineKey, number> = { chipsWon: 0, netExpected: 0, wonWithShowdown: 0, wonWithoutShowdown: 0, euroProfit: 0, euroEvProfit: 0 }
  return [...results.values()]
    .sort((a, b) => a.tournament - b.tournament)
    .map((result) => {
      for (const key of CHART_LINE_KEYS) running[key] += result[key]
      return { ...result, ...running }
    })
}

export type ChartXAxis = 'hands' | 'date' | 'tournaments'

export function chartView(data: ChartPoint[], axis: ChartXAxis) {
  // The backend already returns cumulative results in filtered hand order.
  const points = axis === 'tournaments' ? perTournament(data) : data
  const categories = points.map((point, index) => {
    if (axis === 'hands') return String(index + 1)
    if (axis === 'tournaments') return String(point.tournament)
    return point.label
  })
  return { points, categories }
}
