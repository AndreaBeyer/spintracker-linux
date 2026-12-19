import { expect, it, vi } from 'vitest'
import { useBrushChart } from './useBrushChart'

const { chart, cleanups } = vi.hoisted(() => ({
  chart: { on: vi.fn(), off: vi.fn(), resize: vi.fn(), dispose: vi.fn() },
  cleanups: [] as (() => void)[],
}))

vi.mock('echarts', () => ({ init: () => chart }))
vi.mock('react', () => ({
  useRef: () => ({ current: null }),
  useEffect: (effect: () => void | (() => void)) => {
    const cleanup = effect()
    if (cleanup) cleanups.push(cleanup)
  },
}))

it('resizes the chart when its container changes without a window resize', () => {
  const observe = vi.fn()
  const disconnect = vi.fn()
  let notify: () => void
  vi.stubGlobal('ResizeObserver', class {
    constructor(callback: () => void) { notify = callback }
    observe = observe
    disconnect = disconnect
  })
  const container = new EventTarget() as HTMLDivElement
  try {
    useBrushChart({ current: container }, true, null)
    expect(observe).toHaveBeenCalledWith(container)
    notify!()
    expect(chart.resize).toHaveBeenCalledOnce()
  } finally {
    cleanups.forEach(cleanup => cleanup())
    vi.unstubAllGlobals()
  }
  expect(disconnect).toHaveBeenCalledOnce()
})
