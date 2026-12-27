import { createElement, type ComponentProps } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it, vi } from 'vitest'
import type { SpotSummary } from '@/utils/ranges'

const state = vi.hoisted(() => ({
  spots: [] as SpotSummary[],
  programs: [],
  programFilter: null,
  setProgramFilter: vi.fn(),
  selectedSpotId: 1,
  selectedScenarioId: 101,
}))

vi.mock('@/stores/userRangesStore', () => ({ useUserRangesStore: () => state }))
vi.mock('react-i18next', () => ({ useTranslation: () => ({ t: (key: string) => key }) }))

import ScenarioTree from './ScenarioTree'

const depths = [25, 20, 15, 10, 9, 8, 7, 6, 5.5, 5, 4.5, 4, 3.5, 3, 2.5, 2, 1]
const props: ComponentProps<typeof ScenarioTree> = {
  onSelect: vi.fn(),
  onNewScenario: vi.fn(),
  onEdit: vi.fn(),
  onDuplicate: vi.fn(),
  onAddDepth: vi.fn(),
  onAddToProgram: vi.fn(),
  onDelete: vi.fn(),
  onNewProgram: vi.fn(),
  onEditProgram: vi.fn(),
}

function render(selected: number) {
  state.spots = [1, 2].map((id) => ({
    id, name: `Test ${id}`, format: '3max', heroPosition: id === 1 ? 'BTN' : 'SB',
    line: id === 1 ? '' : 'BTN:all-in', lineSizes: null, opponent: 'any', studyOnly: false,
    scenarios: depths.map((stackBb, index) => ({ id: id * 100 + index + 1, stackBb })),
  }))
  state.selectedSpotId = selected
  state.selectedScenarioId = selected * 100 + 1
  return renderToStaticMarkup(createElement(ScenarioTree, props))
}

describe('scenario tree depth controls', () => {
  it.each([1, 2])('renders every depth as a button regardless of selected spot %s', (selected) => {
    const html = render(selected)
    const buttons = [...html.matchAll(/<button[^>]*aria-pressed="(true|false)"[^>]*>([\d.]+)<\/button>/g)]
    expect(buttons.map((button) => Number(button[2]))).toEqual([...depths, ...depths])
    expect(buttons.filter((button) => button[1] === 'true')).toHaveLength(1)
    expect(buttons.every((button) => button[0].includes('min-h-7') && button[0].includes('whitespace-nowrap'))).toBe(true)
    expect(html.match(/aria-label="ranges.tree.menu.addDepth"/g)).toHaveLength(2)
    expect(html.match(/flex flex-wrap gap-1 mt-1.5/g)).toHaveLength(2)
    const directory = process.env.SPINTRACKER_SCENARIO_LAYOUT_FIXTURES
    if (directory) writeFileSync(join(directory, `scenario-tree-${selected}.html`), html)
  })
})
