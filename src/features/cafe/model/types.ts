/**
 * Domain model of the `cafe` feature: what the screen renders, free of the
 * transport shape. `api/client.ts` is the only module that maps between the
 * wire DTOs and these types.
 */

/**
 * Ordered build steps of one cup, in the order the core accepts them.
 * The catalogue of options is not part of this union: it arrives from
 * `cafe.get_menu`.
 */
export type BuildStep =
  | 'size'
  | 'base'
  | 'temperature'
  | 'milk'
  | 'flavour'
  | 'extra'
  | 'sugar'
  | 'serve'

/** One selectable catalogue entry. Prices are whole game units. */
export type MenuOption = {
  readonly id: string
  readonly name: string
  readonly price: number
}

/** The component catalogue, one list per step. */
export type Menu = {
  readonly sizes: readonly MenuOption[]
  readonly bases: readonly MenuOption[]
  readonly temperatures: readonly MenuOption[]
  readonly milks: readonly MenuOption[]
  readonly flavours: readonly MenuOption[]
  readonly extras: readonly MenuOption[]
  readonly sugars: readonly MenuOption[]
}

/** Whether the shift is still running or has closed. */
export type ShiftStatus = 'running' | 'finished'

/** One customer waiting for their cup. */
export type Ticket = {
  readonly id: number
  readonly label: string
}

/** A component the player has already placed on the active cup. */
export type ChosenComponent = {
  readonly step: BuildStep
  readonly optionId: string
}

/** The cup currently being built, with the step that comes next. */
export type ActiveTicket = {
  readonly id: number
  readonly label: string
  readonly nextStep: BuildStep
  readonly chosen: readonly ChosenComponent[]
}

/**
 * A shift snapshot.
 *
 * `remainingSeconds` reaches zero when the ten-minute shift closes; the last
 * finished snapshot stays readable until the next `cafe.start_shift`.
 */
export type Shift = {
  readonly status: ShiftStatus
  readonly remainingSeconds: number
  readonly served: number
  readonly target: number
  readonly payout: number
  readonly waiting: readonly Ticket[]
  readonly active: ActiveTicket | null
}
