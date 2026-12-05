import { IpcError } from '@/lib/ipc'

/** Turns a banking rejection into the message shown on the screen. */
export function describeBankFailure(failure: unknown): string {
  if (failure instanceof IpcError) {
    if (failure.code === 'wallet.insufficient_funds') {
      return 'You cannot move more than your wallet holds.'
    }

    return failure.message
  }

  if (failure instanceof Error) {
    return failure.message
  }

  return String(failure)
}
