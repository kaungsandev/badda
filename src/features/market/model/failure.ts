/** Turns a gateway rejection into the message shown through Ding. */
export function describeMarketFailure(failure: unknown): string {
  if (failure instanceof Error) {
    return failure.message
  }

  return String(failure)
}
