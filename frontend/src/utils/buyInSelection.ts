// Existing saved filters may contain a single numeric string rather than an array.
export type BuyInSelection = string | number | number[]
export type BuyInParam = number | number[] | null

export function selectedBuyIns(selection: BuyInSelection): number[] {
  const values = Array.isArray(selection) ? selection : selection === 'all' ? [] : [Number(selection)]
  return [...new Set(values.filter((value) => Number.isFinite(value) && value > 0))].sort((a, b) => a - b)
}

export function toggleBuyIn(selection: BuyInSelection, amount: number): BuyInSelection {
  const selected = selectedBuyIns(selection)
  const next = selected.includes(amount) ? selected.filter((value) => value !== amount) : [...selected, amount]
  return next.length ? selectedBuyIns(next) : 'all'
}

export function buyInParam(selection: BuyInSelection): BuyInParam {
  const selected = selectedBuyIns(selection)
  return selected.length > 1 ? selected : selected[0] ?? null
}
