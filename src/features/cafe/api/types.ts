/**
 * Wire types of the `cafe` feature.
 *
 * Every type here mirrors a Rust DTO under
 * `src-tauri/src/features/cafe/dto/` field-for-field (ADR 0003). The Rust side
 * is the source of truth: this file never gains a field it does not have.
 */

/** One catalogue entry. Mirrors `MenuOptionDto` in `dto/menu_dto.rs`. */
export type MenuOptionDto = {
  id: string
  name: string
  price: number
}

/** Response of `cafe.get_menu`. Mirrors `MenuDto` in `dto/menu_dto.rs`. */
export type MenuDto = {
  sizes: MenuOptionDto[]
  bases: MenuOptionDto[]
  temperatures: MenuOptionDto[]
  milks: MenuOptionDto[]
  flavours: MenuOptionDto[]
  extras: MenuOptionDto[]
  sugars: MenuOptionDto[]
}

/**
 * The eight build steps on the wire, in the order the core accepts them.
 * Mirrors `ComponentDto` in `dto/shift_dto.rs` (`snake_case`).
 */
export type ComponentDto =
  | 'size'
  | 'base'
  | 'temperature'
  | 'milk'
  | 'flavour'
  | 'extra'
  | 'sugar'
  | 'serve'

/** Request of `cafe.start_shift`. Mirrors `StartShiftRequestDto`. */
export type StartShiftRequestDto = {
  userId: string
}

/** Request of `cafe.accept_order`. Mirrors `AcceptOrderRequestDto`. */
export type AcceptOrderRequestDto = {
  orderId: number
}

/** Request of `cafe.add_component`. Mirrors `AddComponentRequestDto`. */
export type AddComponentRequestDto = {
  component: ComponentDto
  optionId: string
}

/** Mirrors `ShiftStatusDto` in `dto/shift_dto.rs`. */
export type ShiftStatusDto = 'running' | 'finished'

/** One waiting ticket. Mirrors `TicketDto` in `dto/shift_dto.rs`. */
export type TicketDto = {
  id: number
  label: string
}

/** One component already placed. Mirrors `ChosenComponentDto`. */
export type ChosenComponentDto = {
  component: ComponentDto
  optionId: string
}

/** The cup being built. Mirrors `ActiveTicketDto` in `dto/shift_dto.rs`. */
export type ActiveTicketDto = {
  id: number
  label: string
  nextStep: ComponentDto
  chosen: ChosenComponentDto[]
}

/**
 * Response of every cafe command that returns a shift.
 * Mirrors `ShiftDto` in `dto/shift_dto.rs`.
 */
export type ShiftDto = {
  status: ShiftStatusDto
  remainingSeconds: number
  served: number
  target: number
  payout: number
  waiting: TicketDto[]
  active: ActiveTicketDto | null
}
