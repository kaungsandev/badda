import { useCallback, useEffect, useRef, useState } from 'react'

import {
  dealBlackjack,
  doubleBlackjack,
  getBlackjackState,
  hitBlackjack,
  splitBlackjack,
  standBlackjack,
} from '../api/client'
import { describeBlackjackFailure } from '../lib/failure'
import type { BlackjackRound } from '../model/types'

/**
 * Application service of the blackjack table.
 *
 * The core owns the deck, the hand totals, the dealer and every payout; the
 * hook only sends the intent, keeps the returned table and exposes the pending
 * state. Opening the dialog asks the core for a round that is still active, so
 * a closed popup does not lose the hand. The stake is already held by the core
 * and is forfeited only if the application process ends mid-hand.
 */
export function useBlackjack(userId: string) {
  const [table, setTable] = useState<BlackjackRound | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [isBusy, setIsBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const isMounted = useRef(true)
  const isRunning = useRef(false)

  useEffect(() => {
    isMounted.current = true

    return () => {
      isMounted.current = false
    }
  }, [])

  const load = useCallback(async () => {
    if (isRunning.current) {
      return
    }

    isRunning.current = true
    setIsLoading(true)
    setError(null)

    try {
      const next = await getBlackjackState({ userId })

      if (isMounted.current) {
        setTable(next)
      }
    } catch (failure) {
      if (isMounted.current) {
        setError(describeBlackjackFailure(failure))
      }
    } finally {
      isRunning.current = false

      if (isMounted.current) {
        setIsLoading(false)
      }
    }
  }, [userId])

  useEffect(() => {
    void load()
  }, [load])

  const run = useCallback(
    async (command: () => Promise<BlackjackRound>): Promise<boolean> => {
      if (isRunning.current) {
        return false
      }

      isRunning.current = true
      setIsBusy(true)
      setError(null)

      try {
        const next = await command()

        if (isMounted.current) {
          setTable(next)
        }

        return true
      } catch (failure) {
        if (isMounted.current) {
          setError(describeBlackjackFailure(failure))
        }

        return false
      } finally {
        isRunning.current = false

        if (isMounted.current) {
          setIsBusy(false)
        }
      }
    },
    [],
  )

  const deal = useCallback(
    (bet: number) => run(() => dealBlackjack({ userId, bet })),
    [run, userId],
  )

  const hit = useCallback(() => run(() => hitBlackjack({ userId })), [run, userId])

  const stand = useCallback(() => run(() => standBlackjack({ userId })), [run, userId])

  const double = useCallback(() => run(() => doubleBlackjack({ userId })), [run, userId])

  const split = useCallback(() => run(() => splitBlackjack({ userId })), [run, userId])

  return { table, isLoading, isBusy, error, deal, hit, stand, double, split }
}
