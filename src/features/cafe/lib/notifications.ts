import { toast } from '@yusufceng1z/ding-react'

import { formatAmount } from './format'

/**
 * One short success notification when a shift closes, so the player sees what
 * the shift earned even when the result card is not in view.
 *
 * The payout shown is the amount the core credited to the wallet (ADR 0015).
 */
export function notifyShiftFinished(served: number, earned: number): void {
  toast.success('Shift finished', {
    description: `${served} cups served — ${formatAmount(earned)} earned`,
  })
}

/** Sends command and load failures through the shared notification surface. */
export function notifyCafeFailure(message: string): void {
  toast.error(message)
}

/**
 * How long the wrong-option toast stays on screen.
 *
 * Ding holds `error` toasts until dismissed unless a `duration` is given, so the
 * value is explicit: the correction is short and the player keeps building.
 */
const WRONG_OPTION_DURATION_MS = 3000

/**
 * One short line when a click is not the next step of the ticket.
 *
 * The title is the whole message: the step does not advance, so the player only
 * needs to know the click was wrong, not why.
 */
export function notifyWrongOption(): void {
  toast.error('Wrong option', { duration: WRONG_OPTION_DURATION_MS })
}
