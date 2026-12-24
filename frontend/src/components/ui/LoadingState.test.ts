import { createElement } from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it, vi } from 'vitest'

vi.mock('react-i18next', () => ({ useTranslation: () => ({ t: () => 'Loading...' }) }))

import LoadingState from './LoadingState'

describe('loading state', () => {
  it('reserves panel height and centers a labelled status in both directions', () => {
    const html = renderToStaticMarkup(createElement(LoadingState))
    expect(html).toContain('role="status"')
    expect(html).toContain('items-center justify-center')
    expect(html).toContain('min-h-[320px]')
    expect(html).toContain('Loading...')
    expect(html).toContain('aria-hidden="true"')
  })

  it('reserves viewport-relative space for page loading', () => {
    const html = renderToStaticMarkup(createElement(LoadingState, { size: 'page' }))
    expect(html).toContain('min-h-[50vh]')
  })

  it('uses a compact but non-collapsing state for dialogs and nested lists', () => {
    const html = renderToStaticMarkup(createElement(LoadingState, { size: 'compact', label: 'Loading hands' }))
    expect(html).toContain('min-h-24')
    expect(html).toContain('Loading hands')
  })
})
