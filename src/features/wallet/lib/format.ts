const amount = new Intl.NumberFormat('en-US')

/** Whole game units with thousands separators: `27800` → `27,800`. */
export function formatAmount(value: number): string {
  return amount.format(value)
}
