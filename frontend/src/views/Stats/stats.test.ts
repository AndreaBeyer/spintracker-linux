import { expect, it } from 'vitest'
import { readFileSync } from 'node:fs'

const css = readFileSync(new URL('./stats.css', import.meta.url), 'utf8')

it('prevents WebKitGTK from painting a light native background over dark analysis selects', () => {
  const rule = css.match(/\.stats-page \.field select\s*\{([^}]*)\}/)?.[1] ?? ''
  expect(rule).toContain('appearance: none')
  expect(rule).toContain('color-scheme: dark')
})
