import { IpcError, invokeCommand } from '@/lib/ipc'

import type {
  ActiveTicket,
  BuildStep,
  ChosenComponent,
  Menu,
  MenuOption,
  Shift,
  ShiftStatus,
  Ticket,
} from '../model/types'
import type {
  AcceptOrderRequestDto,
  ActiveTicketDto,
  AddComponentRequestDto,
  ChosenComponentDto,
  ComponentDto,
  MenuDto,
  MenuOptionDto,
  ShiftDto,
  StartShiftRequestDto,
  TicketDto,
} from './types'

/**
 * Command ids of the `cafe` feature. `<feature>.<verb>_<noun>` (§6).
 * Every argument is the single `request` object the Rust command takes.
 */
export const CAFE_COMMANDS = {
  getMenu: 'cafe.get_menu',
  startShift: 'cafe.start_shift',
  getShift: 'cafe.get_shift',
  acceptOrder: 'cafe.accept_order',
  addComponent: 'cafe.add_component',
  abandonShift: 'cafe.abandon_shift',
} as const

/** The code the core answers when a click is not the next step of the ticket. */
const WRONG_COMPONENT_CODE = 'cafe.wrong_component'

/**
 * Whether a rejection is the core refusing a step or an option.
 *
 * Only the gateway knows the transport error type, so the check lives here; the
 * screen asks this instead of matching an error string itself.
 */
export function isWrongComponent(failure: unknown): boolean {
  return failure instanceof IpcError && failure.code === WRONG_COMPONENT_CODE
}

/** Domain step → wire step, in one table so a rename cannot drift silently. */
const COMPONENT_DTO: Record<BuildStep, ComponentDto> = {
  size: 'size',
  base: 'base',
  temperature: 'temperature',
  milk: 'milk',
  flavour: 'flavour',
  extra: 'extra',
  sugar: 'sugar',
  serve: 'serve',
}

function toMenuOption(dto: MenuOptionDto): MenuOption {
  return { id: dto.id, name: dto.name, price: dto.price }
}

function toMenu(dto: MenuDto): Menu {
  return {
    sizes: dto.sizes.map(toMenuOption),
    bases: dto.bases.map(toMenuOption),
    temperatures: dto.temperatures.map(toMenuOption),
    milks: dto.milks.map(toMenuOption),
    flavours: dto.flavours.map(toMenuOption),
    extras: dto.extras.map(toMenuOption),
    sugars: dto.sugars.map(toMenuOption),
  }
}

function toTicket(dto: TicketDto): Ticket {
  return { id: dto.id, label: dto.label }
}

function toChosenComponent(dto: ChosenComponentDto): ChosenComponent {
  return { step: dto.component, optionId: dto.optionId }
}

function toActiveTicket(dto: ActiveTicketDto): ActiveTicket {
  return {
    id: dto.id,
    label: dto.label,
    nextStep: dto.nextStep,
    chosen: dto.chosen.map(toChosenComponent),
  }
}

/**
 * Boundary mapping of a shift.
 *
 * `ShiftStatusDto` and `ShiftStatus` are the same two strings by contract; the
 * domain keeps its own union so the model imports no transport type.
 */
function toShift(dto: ShiftDto): Shift {
  const status: ShiftStatus = dto.status

  return {
    status,
    remainingSeconds: dto.remainingSeconds,
    served: dto.served,
    target: dto.target,
    payout: dto.payout,
    waiting: dto.waiting.map(toTicket),
    active: dto.active === null ? null : toActiveTicket(dto.active),
  }
}

/**
 * The component catalogue. Static: it never changes at runtime.
 * One call per screen; every option id the shift commands accept comes from it.
 */
export async function getMenu(): Promise<Menu> {
  const menu = await invokeCommand<MenuDto>(CAFE_COMMANDS.getMenu)

  return toMenu(menu)
}

/**
 * Opens a shift owned by `userId` and admits the first customer at 0:00. The
 * payout is credited to that account when the shift closes (ADR 0015).
 * Rejects with `IpcError`; `cafe.shift_already_running` while a shift is
 * unfinished.
 */
export async function startShift(userId: string): Promise<Shift> {
  const request: StartShiftRequestDto = { userId }
  const shift = await invokeCommand<ShiftDto>(CAFE_COMMANDS.startShift, { request })

  return toShift(shift)
}

/**
 * The current or last finished shift, advanced to now.
 * Answers `null` until the first `cafe.start_shift`.
 */
export async function getShift(): Promise<Shift | null> {
  const shift = await invokeCommand<ShiftDto | null>(CAFE_COMMANDS.getShift)

  return shift === null ? null : toShift(shift)
}

/**
 * Takes one waiting ticket into the build area.
 * Rejects with `cafe.order_not_queued`, `cafe.order_in_progress` or
 * `cafe.shift_finished`.
 */
export async function acceptOrder(orderId: number): Promise<Shift> {
  const request: AcceptOrderRequestDto = { orderId }
  const shift = await invokeCommand<ShiftDto>(CAFE_COMMANDS.acceptOrder, { request })

  return toShift(shift)
}

/**
 * Places one component, or serves the cup on the closing `serve` step.
 *
 * The core ignores `optionId` for `serve`; an empty string is sent there. A
 * step out of order or an option that does not match the ticket rejects with
 * `cafe.wrong_component` and does not advance.
 */
export async function addComponent(step: BuildStep, optionId = ''): Promise<Shift> {
  const request: AddComponentRequestDto = { component: COMPONENT_DTO[step], optionId }
  const shift = await invokeCommand<ShiftDto>(CAFE_COMMANDS.addComponent, { request })

  return toShift(shift)
}

/**
 * Ends the shift before its length: the queue and the active cup are discarded
 * and the payout is halved. Rejects with `cafe.no_shift` or
 * `cafe.shift_finished`.
 */
export async function abandonShift(): Promise<Shift> {
  const shift = await invokeCommand<ShiftDto>(CAFE_COMMANDS.abandonShift)

  return toShift(shift)
}
