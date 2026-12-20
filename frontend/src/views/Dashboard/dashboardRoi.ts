export function dashboardRoi(buyIns: number | null, profit: number, evProfit: number, unpriced: number) {
  if (unpriced || !buyIns || buyIns <= 0 || !Number.isFinite(buyIns)) {
    return { actual: null, theoretical: null }
  }
  return {
    actual: Number.isFinite(profit) ? profit / buyIns : null,
    theoretical: Number.isFinite(evProfit) ? evProfit / buyIns : null,
  }
}
