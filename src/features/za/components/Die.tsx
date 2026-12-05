import { cn } from '@/lib/utils'

/** Pip positions of a six-sided die on a 3×3 grid, indexed from 0. */
const PIPS: Record<number, readonly number[]> = {
  1: [4],
  2: [0, 8],
  3: [0, 4, 8],
  4: [0, 2, 6, 8],
  5: [0, 2, 4, 6, 8],
  6: [0, 2, 3, 5, 6, 8],
}

type DieProps = {
  readonly value: number
  readonly isRolling?: boolean
}

/** One die face. Presentational: the value comes from the resolved round. */
export function Die({ value, isRolling = false }: DieProps) {
  const pips = PIPS[value] ?? []
  const label = isRolling ? 'Rolling die' : `Die showing ${value}`

  return (
    <div className={cn(isRolling && 'animate-bounce')}>
      <div
        role="img"
        aria-label={label}
        className={cn(
          'grid size-20 grid-cols-3 grid-rows-3 gap-1 rounded-2xl border border-border bg-background p-3 shadow-sm',
          isRolling && 'animate-spin',
        )}
      >
        {Array.from({ length: 9 }, (_, index) => (
          <span key={index} className="grid place-items-center">
            {pips.includes(index) ? (
              <span className="size-2 rounded-full bg-foreground" />
            ) : null}
          </span>
        ))}
      </div>
    </div>
  )
}
