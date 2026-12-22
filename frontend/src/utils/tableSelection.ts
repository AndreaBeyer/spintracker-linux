export type TableSelection = number | number[] | null
export const TABLE_COUNTS = [1, 2, 3, 4, 5, 6] as const

export function selectedTableCounts(selection: TableSelection): number[] {
  const values = Array.isArray(selection) ? selection : selection === null ? [] : [selection]
  return [...new Set(values.filter((value) => Number.isInteger(value) && value >= 1 && value <= 6))].sort((a, b) => a - b)
}

export function toggleTableCount(selection: TableSelection, count: number): TableSelection {
  const values = selectedTableCounts(selection)
  const next = selectedTableCounts(values.includes(count) ? values.filter((value) => value !== count) : [...values, count])
  return next.length > 1 ? next : next[0] ?? null
}
