import { listen, type UnlistenFn } from '@tauri-apps/api/event'

import {
  WALLET_BALANCE_CHANGED_EVENT,
  type WalletBalanceChangedDto,
} from '@/lib/events'

import type { Wallet } from '../model/types'

/**
 * Subscribes to `wallet:balance_changed` for one account.
 *
 * The event is broadcast to every window, so a change of another account is
 * ignored. Resolves to the unsubscribe function `listen` returns.
 */
export async function onBalanceChanged(
  userId: string,
  handler: (wallet: Wallet) => void,
): Promise<UnlistenFn> {
  return listen<WalletBalanceChangedDto>(WALLET_BALANCE_CHANGED_EVENT, (event) => {
    if (event.payload.userId !== userId) {
      return
    }

    handler({ userId: event.payload.userId, balance: event.payload.balance })
  })
}
