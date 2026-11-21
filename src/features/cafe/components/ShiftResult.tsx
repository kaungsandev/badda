import { Award, Coffee } from 'lucide-react'

import { Button } from '@/components/ui/Button'

import { formatAmount } from '../lib/format'
import type { Shift } from '../model/types'

type ShiftResultProps = {
  readonly shift: Shift
  readonly isBusy: boolean
  readonly onStart: () => void
}

/** The closed-shift snapshot: cups served, the payout and what it means. */
export function ShiftResult({ shift, isBusy, onStart }: ShiftResultProps) {
  const reachedTarget = shift.served >= shift.target

  return (
    <section
      aria-labelledby="shift-result-title"
      className="w-full max-w-xl rounded-3xl border border-border bg-background p-6 text-center sm:p-8"
    >
      <div className="mx-auto grid size-14 place-items-center rounded-2xl bg-primary/10 text-primary">
        {reachedTarget ? (
          <Award aria-hidden="true" className="size-7" />
        ) : (
          <Coffee aria-hidden="true" className="size-7" />
        )}
      </div>
      <h2 id="shift-result-title" className="mt-4 font-serif text-2xl font-semibold">
        Shift finished
      </h2>
      <p className="mt-2 text-sm text-muted-foreground">
        {shift.served} of {shift.target} cups served
      </p>

      <div className="my-6 rounded-2xl bg-muted/60 p-5">
        <p className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
          Payout
        </p>
        <p className="mt-1 font-mono text-3xl font-semibold tabular-nums">
          {formatAmount(shift.payout)}
        </p>
        <p className="mt-2 text-xs text-muted-foreground">
          {reachedTarget
            ? 'The target was reached, so the full share is paid.'
            : 'Below the target, so the share is halved.'}
        </p>
      </div>

      <Button type="button" disabled={isBusy} onClick={onStart}>
        <Coffee aria-hidden="true" />
        Start another shift
      </Button>
    </section>
  )
}
