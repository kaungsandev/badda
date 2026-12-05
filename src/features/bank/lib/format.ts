const wholeKyats = new Intl.NumberFormat('en-US')

export function formatAmount(amount: number): string {
  return `Ks ${wholeKyats.format(amount)}`
}

export function formatDay(day: string): string {
  return day
}
