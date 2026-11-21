const amount = new Intl.NumberFormat('en-US')

/** Whole game units with thousands separators: `27800` → `27,800`. */
export function formatAmount(value: number): string {
  return amount.format(value)
}

/** Remaining shift time as `mm:ss`; never negative. */
export function formatClock(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds))
  const minutes = Math.floor(safe / 60)
  const seconds = safe % 60

  return `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`
}
