import { Coffee } from 'lucide-react'

import { chosenOptionName } from '../lib/steps'
import type { ActiveTicket, Menu } from '../model/types'

type CupPreviewProps = {
  readonly active: ActiveTicket | null
  readonly menu: Menu
}

function isIcedOrder(active: ActiveTicket | null): boolean {
  if (active === null) {
    return false
  }

  return (
    active.chosen.some(
      (component) => component.step === 'temperature' && component.optionId === 'iced',
    ) || active.label.split(/\s+/).includes('Iced')
  )
}

function cupSizeClass(active: ActiveTicket | null): string {
  const selectedSize = active?.chosen.find((component) => component.step === 'size')?.optionId
  const sizeId =
    selectedSize ??
    (active?.label.startsWith('Extra Large')
      ? 'extra_large'
      : active?.label.startsWith('Large')
        ? 'large'
        : 'medium')

  if (sizeId === 'medium') {
    return 'h-24 w-16'
  }

  if (sizeId === 'large') {
    return 'h-28 w-20'
  }

  return 'h-32 w-24'
}

function HotCup({ sizeClass }: { readonly sizeClass: string }) {
  return (
    <div
      className={`relative z-10 mb-3 flex ${sizeClass} flex-col rounded-b-2xl border-2 border-foreground/50 bg-background shadow-md`}
    >
      <div className="absolute -top-2 left-[-0.375rem] right-[-0.375rem] z-20 h-4 rounded-full border-2 border-foreground/60 bg-secondary" />
      <div className="mt-2 h-3 shrink-0 border-b border-foreground/15" />
      <div className="relative flex flex-1 flex-col justify-center overflow-hidden bg-primary text-primary-foreground">
        <div className="absolute inset-0 flex justify-evenly px-2">
          {[0, 1, 2, 3].map((stripe) => (
            <span key={stripe} className="h-full border-l border-primary-foreground/20" />
          ))}
        </div>
        <Coffee aria-hidden="true" className="relative mx-auto size-4" />
      </div>
      <div className="mx-auto my-1 h-1 w-1/2 rounded-full bg-foreground/20" />
    </div>
  )
}

function IcedCup({ sizeClass }: { readonly sizeClass: string }) {
  return (
    <div
      className={`relative z-10 mb-3 flex ${sizeClass} flex-col rounded-b-2xl border-2 border-primary/60 bg-background/40 shadow-md`}
    >
      <div className="absolute -top-2 left-[-0.375rem] right-[-0.375rem] z-20 h-4 rounded-full border-2 border-primary/60 bg-secondary" />
      <div className="absolute -top-6 right-4 z-30 h-9 w-1.5 rounded-full bg-primary/70" />
      <div className="relative mt-3 flex flex-1 flex-col overflow-hidden rounded-b-xl bg-ink-900/80">
        <div className="flex flex-1 items-start justify-center gap-1 px-2 pt-2">
          <span className="mt-1 size-2.5 rotate-6 rounded-sm border border-foreground/50 bg-paper-50/80" />
          <span className="size-2.5 rotate-12 rounded-sm border border-foreground/50 bg-paper-50/80" />
          <span className="mt-2 size-2.5 -rotate-6 rounded-sm border border-foreground/50 bg-paper-50/80" />
        </div>
        <div className="grid h-6 shrink-0 place-items-center bg-primary text-primary-foreground">
          <Coffee aria-hidden="true" className="size-3.5" />
        </div>
      </div>
      <div className="mx-auto my-1 h-1 w-1/2 rounded-full bg-foreground/20" />
    </div>
  )
}

/** CSS-built hot and iced cup illustrations with the current recipe preview. */
export function CupPreview({ active, menu }: CupPreviewProps) {
  const iced = isIcedOrder(active)
  const sizeClass = cupSizeClass(active)

  return (
    <aside className="flex min-h-0 flex-col rounded-2xl bg-muted/50 p-3">
      <p className="shrink-0 text-[0.65rem] font-semibold uppercase tracking-[0.16em] text-muted-foreground">
        Your cup
      </p>
      <h3 className="shrink-0 font-serif text-sm font-semibold">Coming together</h3>

      <div
        role="img"
        aria-label={
          iced
            ? 'Illustration of an iced coffee in a clear glass'
            : 'Illustration of a hot coffee cup'
        }
        className="relative mx-auto my-1 flex h-36 w-40 shrink-0 items-end justify-center"
      >
        <div className="absolute bottom-2 h-3 w-36 rounded-[50%] bg-foreground/10" />
        {iced ? <IcedCup sizeClass={sizeClass} /> : <HotCup sizeClass={sizeClass} />}
      </div>

      <div className="h-28 shrink-0">
        {active?.chosen.length ? (
          <ul aria-label="Ingredients in this cup" className="flex flex-wrap content-start gap-1.5">
            {active.chosen.map((component) => (
              <li
                key={component.step}
                className="whitespace-nowrap rounded-full bg-background px-2.5 py-1 text-[0.68rem] text-muted-foreground"
              >
                {chosenOptionName(menu, component.step, component.optionId)}
              </li>
            ))}
          </ul>
        ) : (
          <p className="text-xs leading-relaxed text-muted-foreground">
            Choose ingredients to build the customer’s drink.
          </p>
        )}
      </div>
    </aside>
  )
}
