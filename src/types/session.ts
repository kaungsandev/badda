/**
 * The player the UI knows about after a successful sign-in or registration.
 * It is a projection of the account row the Rust core owns (ADR 0004): the
 * composition root holds it for the lifetime of the window, nothing persists
 * it, and it is discarded when the window closes.
 */
export type SignedInUser = {
  readonly id: string
  readonly username: string
  /** IANA timezone stored with the account (ADR 0025). */
  readonly timezone: string
}
