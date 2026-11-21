import { invokeCommand } from '@/lib/ipc'

import type { Wallet } from '../model/types'
import type { BalanceDto, GetBalanceRequestDto } from './types'

/**
 * Command ids of the `wallet` feature. `<feature>.<verb>_<noun>` (§6).
 * The payload is always the single `request` object the Rust command takes.
 */
export const WALLET_COMMANDS = {
  getBalance: 'wallet.get_balance',
} as const

/** Boundary mapping: the DTO shape is the wire contract, not the UI model. */
function toWallet(dto: BalanceDto): Wallet {
  return { userId: dto.userId, balance: dto.balance }
}

/**
 * The account's balance, in whole game units.
 *
 * An account that has never been credited answers `0`; reading creates no row.
 * Rejects with `IpcError`, `core.storage_unavailable` when the database fails.
 */
export async function getBalance(userId: string): Promise<Wallet> {
  const request: GetBalanceRequestDto = { userId }
  const dto = await invokeCommand<BalanceDto>(WALLET_COMMANDS.getBalance, { request })

  return toWallet(dto)
}
