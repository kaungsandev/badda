import { useEffect, useState } from 'react'
import type { UnlistenFn } from '@tauri-apps/api/event'

import { getBalance } from '../api/client'
import { onBalanceChanged } from '../api/events'

/**
 * The account's balance and its live updates.
 *
 * Reads once on mount, then replaces the value whenever the core reports a
 * credit for this account. `null` means "not known yet": the sidebar renders a
 * placeholder rather than a wrong `0`.
 */
export function useWalletBalance(userId: string): number | null {
  const [balance, setBalance] = useState<number | null>(null)

  useEffect(() => {
    let isActive = true
    let unlisten: UnlistenFn | null = null

    void getBalance(userId)
      .then((wallet) => {
        if (isActive) {
          setBalance(wallet.balance)
        }
      })
      .catch(() => {
        // The balance stays unknown; a later event or mount reads it again.
      })

    void onBalanceChanged(userId, (wallet) => {
      if (isActive) {
        setBalance(wallet.balance)
      }
    })
      .then((stop) => {
        if (isActive) {
          unlisten = stop
        } else {
          stop()
        }
      })
      .catch(() => {
        // Without the subscription the read value still stands.
      })

    return () => {
      isActive = false
      unlisten?.()
    }
  }, [userId])

  return balance
}
