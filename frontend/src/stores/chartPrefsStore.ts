import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import type { ChartXAxis } from '@/utils/chartPoints'

type EuroAxis = Exclude<ChartXAxis, 'hands'>

interface ChartPrefsState {
  chipAxis: ChartXAxis
  xAxis: EuroAxis
  setChipAxis: (axis: ChartXAxis) => void
  setXAxis: (axis: EuroAxis) => void
}

export function restoreAxes(stored: Partial<ChartPrefsState>) {
  // Older versions saved a single explicit choice for both modes.
  const shared = stored.xAxis === 'date' || stored.xAxis === 'tournaments' ? stored.xAxis : undefined
  const chipAxis = stored.chipAxis
  return {
    xAxis: shared ?? 'date',
    chipAxis: chipAxis === 'hands' || chipAxis === 'date' || chipAxis === 'tournaments'
      ? chipAxis
      : shared ?? 'hands',
  } as const
}

export const useChartPrefsStore = create<ChartPrefsState>()(
  persist(
    (set) => ({
      ...restoreAxes({}),
      setChipAxis: (chipAxis) => set({ chipAxis }),
      setXAxis: (xAxis) => set({ xAxis }),
    }),
    {
      name: 'spintracker-chart-prefs',
      merge: (persisted, current) => ({
        ...current,
        ...restoreAxes((persisted ?? {}) as Partial<ChartPrefsState>),
      }),
    },
  ),
)
