import { invokeCommand } from '@/lib/ipc'

import type {
  BlackjackRequest,
  BlackjackState,
  DealBlackjackRequest,
  DiceBetRequest,
  DiceResult,
} from './types'

/** Gateway: the only module in `za` that calls the Rust core. */
export function playDice(request: DiceBetRequest): Promise<DiceResult> {
  return invokeCommand<DiceResult>('za.play_dice', { request })
}

export function dealBlackjack(request: DealBlackjackRequest): Promise<BlackjackState> {
  return invokeCommand<BlackjackState>('za.deal_blackjack', { request })
}

export function getBlackjackState(request: BlackjackRequest): Promise<BlackjackState> {
  return invokeCommand<BlackjackState>('za.get_blackjack_state', { request })
}

export function hitBlackjack(request: BlackjackRequest): Promise<BlackjackState> {
  return invokeCommand<BlackjackState>('za.hit_blackjack', { request })
}

export function standBlackjack(request: BlackjackRequest): Promise<BlackjackState> {
  return invokeCommand<BlackjackState>('za.stand_blackjack', { request })
}

export function doubleBlackjack(request: BlackjackRequest): Promise<BlackjackState> {
  return invokeCommand<BlackjackState>('za.double_blackjack', { request })
}

export function splitBlackjack(request: BlackjackRequest): Promise<BlackjackState> {
  return invokeCommand<BlackjackState>('za.split_blackjack', { request })
}
