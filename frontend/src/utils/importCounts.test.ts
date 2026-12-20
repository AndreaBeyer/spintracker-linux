import { expect, it } from 'vitest'
import i18n from '../i18n'
import { formatImportCounts } from './importCounts'

it('reports duplicates without claiming any new hands', () => {
  const counts = { handsImported: 0, handsDuplicates: 307, handsRejected: 0 }
  expect(formatImportCounts(i18n.getFixedT('fr'), counts)).toBe('Aucune nouvelle main · 307 doublons ignorés')
  expect(formatImportCounts(i18n.getFixedT('en'), counts)).toBe('No new hands · 307 duplicates skipped')
})

it('separates rejected hands from duplicates', () => {
  const counts = { handsImported: 2, handsDuplicates: 1, handsRejected: 3 }
  expect(formatImportCounts(i18n.getFixedT('fr'), counts)).toBe('2 nouvelles mains · 1 doublon ignoré · 3 mains rejetées')
  expect(formatImportCounts(i18n.getFixedT('en'), counts)).toBe('2 new hands · 1 duplicate skipped · 3 hands rejected')
})
