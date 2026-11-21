import { Wallet } from 'lucide-react'

import { useWalletBalance } from '../hooks/useWalletBalance'
import { formatAmount } from '../lib/format'

type WalletBalanceProps = {
  readonly userId: string
}

/**
 * The player's money, shown under the profile in the sidebar.
 *
 * Reading and the live update live in the hook. `—` means the balance is not
 * known yet, never that it is zero.
 */
export function WalletBalance({ userId }: WalletBalanceProps) {
  const balance = useWalletBalance(userId)

  return (
    <div
      aria-label="Wallet balance"
      className="flex items-center justify-between gap-2 px-3 pb-3 text-sm"
    >
      <span className="flex items-center gap-2 text-muted-foreground">
        <Wallet aria-hidden="true" className="size-4" />
        Balance
      </span>
      <span className="font-mono tabular-nums">
        {balance === null ? '—' : formatAmount(balance)}
      </span>
    </div>
  )
}
