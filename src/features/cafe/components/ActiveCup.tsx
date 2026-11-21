import {
  Check,
  Coffee,
  CupSoda,
  Droplet,
  Milk,
  Plus,
  Sparkles,
  Wind,
  type LucideIcon,
} from 'lucide-react'

import { Button } from '@/components/ui/Button'

import { CupPreview } from './CupPreview'
import { formatAmount } from '../lib/format'
import { chosenOptionName, optionName, optionsForStep, STEP_LABELS } from '../lib/steps'
import type { ActiveTicket, BuildStep, Menu, MenuOption } from '../model/types'

type ActiveCupProps = {
  readonly menu: Menu
  readonly active: ActiveTicket | null
  readonly isBusy: boolean
  readonly onPlaceComponent: (step: BuildStep, optionId: string) => void
  readonly onServe: () => void
}

type OptionGroupSpec = {
  readonly label: string
  readonly ids: readonly string[]
}

type OptionGroup = {
  readonly label: string
  readonly options: readonly MenuOption[]
}

const ORDERED_STEPS: readonly Exclude<BuildStep, 'serve'>[] = [
  'size',
  'base',
  'temperature',
  'milk',
  'flavour',
  'extra',
  'sugar',
]

const OPTION_ICON_DIRECTORIES: Record<Exclude<BuildStep, 'serve'>, string> = {
  size: 'cup-sizes',
  base: 'coffee',
  temperature: 'temperature',
  milk: 'milk-types',
  flavour: 'flavour',
  extra: 'extra',
  sugar: 'sugar-level',
}

const STEP_ICONS: Record<BuildStep, LucideIcon> = {
  size: CupSoda,
  base: Coffee,
  temperature: Wind,
  milk: Milk,
  flavour: Sparkles,
  extra: Plus,
  sugar: Droplet,
  serve: Coffee,
}

const OPTION_GROUPS: Partial<
  Record<Exclude<BuildStep, 'serve'>, readonly OptionGroupSpec[]>
> = {
  base: [
    {
      label: 'Brewed & cold coffee',
      ids: ['brew', 'black_coffee', 'cold_brew', 'signature_iced_coffee'],
    },
    {
      label: 'Espresso bar',
      ids: ['espresso', 'americano', 'cappuccino', 'latte', 'mocha', 'flat_white', 'piccolo'],
    },
  ],
  flavour: [
    { label: 'No flavour', ids: ['none'] },
    { label: 'Classic', ids: ['caramel', 'vanilla'] },
    {
      label: 'Signature',
      ids: ['white_chocolate', 'mocha_caramel', 'irish_nut_creme', 'chocolate_macadamia'],
    },
  ],
  extra: [
    { label: 'No extra', ids: ['none'] },
    { label: 'Coffee add-ons', ids: ['extra_shot', 'extra_foam'] },
    { label: 'Fruit add-ons', ids: ['lemon', 'yuzu', 'orange', 'apple'] },
  ],
}

function optionGroups(
  step: Exclude<BuildStep, 'serve'>,
  options: readonly MenuOption[],
): readonly OptionGroup[] {
  const specs = OPTION_GROUPS[step]

  if (!specs) {
    return [{ label: '', options }]
  }

  const assignedIds = new Set<string>()
  const groups = specs.map((spec) => {
    const groupedOptions = options.filter((option) => spec.ids.includes(option.id))
    groupedOptions.forEach((option) => assignedIds.add(option.id))

    return { label: spec.label, options: groupedOptions }
  })
  const otherOptions = options.filter((option) => !assignedIds.has(option.id))

  if (otherOptions.length > 0) {
    groups.push({ label: 'Other', options: otherOptions })
  }

  return groups.filter((group) => group.options.length > 0)
}

function OptionIcon({
  step,
  option,
}: {
  readonly step: Exclude<BuildStep, 'serve'>
  readonly option: MenuOption
}) {
  return (
    <img
      src={`/cafe/icons/${OPTION_ICON_DIRECTORIES[step]}/${option.id}.svg`}
      alt=""
      aria-hidden="true"
      className="size-12"
    />
  )
}

/** The seven-step order builder and its live cup preview. */
export function ActiveCup({
  menu,
  active,
  isBusy,
  onPlaceComponent,
  onServe,
}: ActiveCupProps) {
  const currentStep = active?.nextStep ?? null
  const options =
    currentStep === null || currentStep === 'serve' ? [] : optionsForStep(menu, currentStep)
  const groups =
    currentStep === null || currentStep === 'serve' ? [] : optionGroups(currentStep, options)
  const addedCount = Math.min(active?.chosen.length ?? 0, ORDERED_STEPS.length)
  const nextStepLabel =
    currentStep === null
      ? 'Waiting for an order'
      : currentStep === 'serve'
        ? 'Ready to serve'
        : `Next up: ${STEP_LABELS[currentStep]}`
  const orderPrice =
    active?.chosen.reduce((total, component) => {
      const option = optionsForStep(menu, component.step).find(
        (candidate) => candidate.id === component.optionId,
      )

      return total + (option?.price ?? 0)
    }, 0) ?? 0

  return (
    <section
      aria-labelledby="cafe-order-title"
      className="flex min-h-0 min-w-0 flex-col overflow-hidden rounded-2xl border border-border bg-background p-3"
    >
      <div className="flex shrink-0 flex-wrap items-start justify-between gap-3">
        <div className="min-w-0">
          <p className="text-[0.62rem] font-semibold uppercase tracking-[0.16em] text-primary">
            {active
              ? `Order ${String(active.id).padStart(2, '0')} / Customer request`
              : 'Customer request'}
          </p>
          <h2
            id="cafe-order-title"
            className="mt-1 h-12 overflow-hidden line-clamp-2 font-serif text-lg font-semibold leading-tight sm:text-xl"
          >
            {active?.label ?? 'Choose a ticket to get started'}
          </h2>
        </div>
        <span className="inline-flex min-w-28 shrink-0 justify-center rounded-full bg-primary/10 px-4 py-1.5 text-[0.68rem] font-semibold text-primary">
          {active
            ? currentStep === 'serve'
              ? `Price ${formatAmount(orderPrice)}`
              : 'In progress'
            : 'Waiting'}
        </span>
      </div>

      <div className="my-2 shrink-0 border-t border-border" />

      <ol
        aria-label="Drink steps"
        className="grid shrink-0 grid-cols-2 gap-1.5 sm:grid-cols-4 lg:grid-cols-7"
      >
        {ORDERED_STEPS.map((step, index) => {
          const isComplete = active?.chosen.some((component) => component.step === step) ?? false
          const isCurrent = currentStep === step
          const Icon = STEP_ICONS[step]

          return (
            <li
              key={step}
              aria-current={isCurrent ? 'step' : undefined}
              className={`min-w-0 rounded-xl px-2 py-1.5 ${
                isCurrent
                  ? 'bg-primary text-primary-foreground'
                  : isComplete
                    ? 'bg-primary/10 text-primary'
                    : 'bg-muted/70 text-muted-foreground'
              }`}
            >
              <span className="flex items-center gap-1.5 text-[0.63rem] font-semibold">
                {isComplete ? (
                  <Check aria-hidden="true" className="size-3.5 shrink-0" />
                ) : (
                  <Icon aria-hidden="true" className="size-3.5 shrink-0" />
                )}
                <span className="truncate">
                  {index + 1} {STEP_LABELS[step]}
                </span>
              </span>
              <span className="mt-1 block truncate text-[0.6rem] opacity-80">
                {isComplete && active
                  ? chosenOptionName(
                      menu,
                      step,
                      active.chosen.find((component) => component.step === step)?.optionId ?? '',
                    )
                  : isCurrent
                    ? 'Choose now'
                    : 'Not picked'}
              </span>
            </li>
          )
        })}
      </ol>

      <div className="mt-3 grid min-h-0 flex-1 gap-3 overflow-hidden lg:grid-cols-[minmax(0,1fr)_14rem]">
        <div className="flex min-h-0 min-w-0 flex-col overflow-hidden">
          <div className="mb-2 shrink-0">
            <h3 className="font-serif text-lg font-semibold">
              {currentStep === null
                ? 'Choose your order'
                : currentStep === 'serve'
                  ? 'Your cup is ready'
                  : `Choose your ${STEP_LABELS[currentStep].toLowerCase()}`}
            </h3>
          </div>

          {currentStep !== null && currentStep !== 'serve' ? (
            <div
              role="group"
              aria-label={`${STEP_LABELS[currentStep]} options`}
              className="min-h-0 flex-1 overflow-y-auto pr-1"
            >
              <div className="space-y-5">
                {groups.map((group, index) => (
                  <section key={group.label || index} className="space-y-2">
                    {group.label ? (
                      <h4 className="text-[0.62rem] font-semibold uppercase tracking-[0.14em] text-muted-foreground">
                        {group.label}
                      </h4>
                    ) : null}
                    <div
                      className={`grid gap-2 ${
                        currentStep === 'base'
                          ? 'grid-cols-4'
                          : currentStep === 'flavour' || currentStep === 'extra'
                            ? 'grid-cols-2 sm:grid-cols-4'
                            : 'grid-cols-2'
                      }`}
                    >
                      {group.options.map((option) => (
                        <Button
                          key={option.id}
                          type="button"
                          variant="outline"
                          disabled={isBusy}
                          onClick={() => onPlaceComponent(currentStep, option.id)}
                          className="h-auto min-h-[9rem] w-full flex-col justify-start gap-2 whitespace-normal rounded-xl border-border bg-card px-3 py-3 text-center shadow-none hover:border-primary/40 hover:bg-muted/50"
                        >
                          <span className="grid size-16 shrink-0 place-items-center rounded-xl bg-muted text-primary">
                            <OptionIcon step={currentStep} option={option} />
                          </span>
                          <span className="flex min-w-0 flex-1 flex-col items-center">
                            <span className="line-clamp-2 block text-xs font-semibold">
                              {optionName(option)}
                            </span>
                            <span className="mt-1 block text-[0.65rem] font-normal text-muted-foreground">
                              {option.price === 0
                                ? 'No extra cost'
                                : `${formatAmount(option.price)} added`}
                            </span>
                          </span>
                        </Button>
                      ))}
                    </div>
                  </section>
                ))}
              </div>
            </div>
          ) : currentStep === 'serve' ? (
            <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-3 rounded-xl bg-muted/50 p-4 text-center">
              <div className="grid size-11 place-items-center rounded-full bg-primary/10 text-primary">
                <Check aria-hidden="true" className="size-5" />
              </div>
              <p className="text-sm font-medium">All seven ingredients are in.</p>
            </div>
          ) : (
            <p className="rounded-xl bg-muted/50 p-4 text-xs leading-relaxed text-muted-foreground">
              Accept one of the waiting tickets to begin preparing a drink.
            </p>
          )}
        </div>

        <CupPreview active={active} menu={menu} />
      </div>

      <div className="mt-2 flex shrink-0 flex-wrap items-center justify-between gap-3 border-t border-border pt-2">
        <p className="text-xs font-semibold text-primary">
          {addedCount} of {ORDERED_STEPS.length} ingredients added
        </p>
        <p className="text-xs text-muted-foreground">{nextStepLabel}</p>
        <Button
          type="button"
          disabled={isBusy || currentStep !== 'serve'}
          onClick={onServe}
          className="min-w-36"
        >
          <Coffee aria-hidden="true" />
          Serve drink
        </Button>
      </div>
    </section>
  )
}
