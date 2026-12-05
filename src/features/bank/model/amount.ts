/**
 * Reads an amount box as a whole number of Kyats. An empty or malformed box
 * contributes `0`; the core validates the submitted amount again.
 */
export function toAmount(value: string): number {
  const parsed = Number(value)

  if (!Number.isSafeInteger(parsed) || parsed <= 0) {
    return 0
  }

  return parsed
}
