import { ArrowRight, Check } from 'lucide-react'

import type { ActiveTicket, Ticket } from '../model/types'

type TicketQueueProps = {
  readonly tickets: readonly Ticket[]
  readonly active: ActiveTicket | null
  readonly isBusy: boolean
  readonly served: number
  readonly target: number
  readonly onAccept: (orderId: number) => void
}

/** Waiting tickets and the cup currently being prepared. */
export function TicketQueue({
  tickets,
  active,
  isBusy,
  served,
  target,
  onAccept,
}: TicketQueueProps) {
  const progress = target > 0 ? Math.min(100, Math.round((served / target) * 100)) : 0

  return (
    <aside
      aria-labelledby="cafe-queue-title"
      className="flex min-h-0 flex-col rounded-2xl border border-border bg-background p-4 sm:p-5"
    >
      <div>
        <h2 id="cafe-queue-title" className="font-serif text-lg font-semibold">
          At the counter
        </h2>
        <p className="mt-1 text-xs text-muted-foreground">One cup at a time.</p>
        <span className="mt-3 inline-flex rounded-full bg-secondary px-3 py-1 text-xs font-medium text-secondary-foreground">
          {tickets.length} waiting
        </span>
      </div>

      <div className="my-4 border-t border-border" />

      <section aria-labelledby="now-brewing-title">
        <h3
          id="now-brewing-title"
          className="text-[0.62rem] font-semibold uppercase tracking-[0.16em] text-muted-foreground"
        >
          Now brewing
        </h3>
        {active ? (
          <div className="mt-2 rounded-xl bg-primary/10 p-3">
            <div className="flex items-center justify-between gap-2 text-[0.62rem] font-semibold uppercase tracking-wide text-primary">
              <span>Order {String(active.id).padStart(2, '0')}</span>
              <span>In progress</span>
            </div>
            <p className="mt-2 text-sm font-semibold leading-snug">{active.label}</p>
          </div>
        ) : (
          <p className="mt-2 rounded-xl bg-muted/60 p-3 text-xs leading-relaxed text-muted-foreground">
            Accept a waiting ticket to start a cup.
          </p>
        )}
      </section>

      <section aria-labelledby="up-next-title" className="mt-5 flex min-h-0 flex-1 flex-col">
        <h3
          id="up-next-title"
          className="text-[0.62rem] font-semibold uppercase tracking-[0.16em] text-muted-foreground"
        >
          Up next
        </h3>
        {tickets.length > 0 ? (
          <ol className="mt-2 grid content-start gap-1 overflow-y-auto">
            {tickets.map((ticket, index) => (
              <li key={ticket.id}>
                <button
                  type="button"
                  disabled={isBusy || active !== null}
                  onClick={() => onAccept(ticket.id)}
                  className="group flex w-full items-center gap-2 rounded-xl p-2 text-left transition-colors hover:bg-muted/70 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-55"
                >
                  <span className="w-7 shrink-0 text-[0.65rem] font-semibold tabular-nums text-muted-foreground">
                    {String(index + 1).padStart(2, '0')}
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="block text-xs font-medium leading-snug">{ticket.label}</span>
                    <span className="mt-1 block text-[0.65rem] text-muted-foreground">
                      Order {String(ticket.id).padStart(2, '0')}
                    </span>
                  </span>
                  <ArrowRight
                    aria-hidden="true"
                    className="size-4 shrink-0 text-primary opacity-60 transition-opacity group-hover:opacity-100"
                  />
                </button>
              </li>
            ))}
          </ol>
        ) : (
          <p className="mt-2 text-xs text-muted-foreground">No customers waiting.</p>
        )}
      </section>

      <div className="mt-4 border-t border-border pt-4">
        <div className="flex items-center justify-between gap-2 text-[0.68rem]">
          <span className="font-medium">Shift target</span>
          <span className="tabular-nums text-muted-foreground">
            {served} / {target}
          </span>
        </div>
        <div
          role="progressbar"
          aria-label="Cups served toward shift target"
          aria-valuemin={0}
          aria-valuemax={target}
          aria-valuenow={served}
          className="mt-2 h-1.5 overflow-hidden rounded-full bg-secondary"
        >
          <div className="h-full rounded-full bg-primary" style={{ width: `${progress}%` }} />
        </div>
        {served >= target ? (
          <p className="mt-2 flex items-center gap-1 text-[0.68rem] font-medium text-primary">
            <Check aria-hidden="true" className="size-3.5" />
            Target reached
          </p>
        ) : null}
      </div>
    </aside>
  )
}
