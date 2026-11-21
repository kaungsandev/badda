/**
 * Domain model of the `wallet` feature: what the UI renders, free of the
 * transport shape. `api/client.ts` is the only module that maps between the
 * wire DTOs and this type.
 */

/** One account's money, in whole game units. */
export type Wallet = {
  readonly userId: string
  readonly balance: number
}
