/**
 * Turns a rejection from the gateway into the message sent to Ding.
 *
 * The core writes player-facing messages ("That is not the next component of
 * this order."), so `IpcError` and every other `Error` are passed through verbatim.
 * Anything else is stringified rather than replaced by copy this file invents.
 */
export function describeFailure(failure: unknown): string {
  if (failure instanceof Error) {
    return failure.message
  }

  return String(failure)
}
