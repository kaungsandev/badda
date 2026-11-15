/**
 * Turns a rejection from the gateway into the single line the form shows.
 *
 * The core writes player-facing messages ("Invalid username or password."),
 * so an `IpcError` is shown verbatim. Anything else — a missing runtime, a
 * programming error — is shown as its own message rather than replaced by
 * copy this file invents.
 */
export function describeFailure(failure: unknown): string {
  if (failure instanceof Error) {
    return failure.message
  }

  return String(failure)
}
