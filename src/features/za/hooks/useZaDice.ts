import { useCallback, useEffect, useRef, useState } from 'react'

import { playDice } from '../api/client'
import { delay } from '../lib/delay'
import { describeRollFailure } from '../lib/failure'
import type { DiceBet, DiceRoll } from '../model/types'

/** How long the dice animation runs before the result is shown. */
const ROLL_ANIMATION_MS = 900

/**
 * Application service of the dice game.
 *
 * Sends the bet to the core, which owns the wallet debit, the random roll and
 * the return. The hook keeps the last round and the pending state; it never
 * computes an outcome or a payout. The minimum animation time runs alongside
 * the command so the dice visibly roll even when the core answers instantly.
 */
export function useZaDice(userId: string | null) {
  const [isRolling, setIsRolling] = useState(false)
  const [result, setResult] = useState<DiceRoll | null>(null)
  const [error, setError] = useState<string | null>(null)
  const isMounted = useRef(true)
  const isRunning = useRef(false)

  useEffect(() => {
    isMounted.current = true

    return () => {
      isMounted.current = false
    }
  }, [])

  /**
   * Places one round. Resolves `true` when the round was resolved and `false`
   * when the core rejected it; the caller uses this to clear the bet boxes.
   */
  const roll = useCallback(
    async (bet: DiceBet): Promise<boolean> => {
      if (userId === null || isRunning.current) {
        return false
      }

      isRunning.current = true
      setIsRolling(true)
      setResult(null)
      setError(null)

      try {
        const [round] = await Promise.all([
          playDice({ userId, above: bet.above, below: bet.below, equal: bet.equal }),
          delay(ROLL_ANIMATION_MS),
        ])

        if (isMounted.current) {
          setResult(round)
        }

        return true
      } catch (failure) {
        if (isMounted.current) {
          setError(describeRollFailure(failure))
        }

        return false
      } finally {
        isRunning.current = false

        if (isMounted.current) {
          setIsRolling(false)
        }
      }
    },
    [userId],
  )

  return { isRolling, result, error, roll }
}
