import { cn } from '@/lib/utils'

type AvatarProps = {
  /** The display name the initial is taken from. */
  readonly name: string
  readonly className?: string
}

/**
 * Circle with the first character of a name (ADR 0008: no icon needed).
 * Decorative — the name is always rendered next to it — so it is hidden from
 * assistive technology.
 */
function Avatar({ name, className }: AvatarProps) {
  const initial = Array.from(name.trim())[0]?.toLocaleUpperCase() ?? ''

  return (
    <span
      data-slot="avatar"
      aria-hidden="true"
      className={cn(
        'flex size-9 shrink-0 select-none items-center justify-center rounded-full bg-muted text-sm font-medium text-muted-foreground',
        className,
      )}
    >
      {initial}
    </span>
  )
}

export { Avatar }
export type { AvatarProps }
