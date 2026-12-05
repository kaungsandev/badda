import { useCallback, useEffect, useRef, useState } from 'react'

import {
  borrowLoan,
  depositRegular,
  getOverview,
  openFixed,
  repayLoan,
  withdrawRegular,
} from '../api/client'
import { describeBankFailure } from '../model/failure'
import type { BankAction, BankOverview } from '../model/types'
import { finishBankNotification, startBankNotification } from '../lib/notifications'

type ActionMessages = {
  readonly loading: string
  readonly success: string
}

/**
 * Application service of the bank screen (ADR 0025).
 *
 * Loads the fresh overview and sequences one command at a time. Every command
 * returns the new overview, so the hook never recalculates a balance, an
 * interest amount or a charge. There is no timer: opening the screen and every
 * action ask the core, which applies missed local midnights itself.
 */
export function useBank(userId: string | null) {
  const [overview, setOverview] = useState<BankOverview | null>(null)
  const [isLoading, setIsLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [pendingAction, setPendingAction] = useState<BankAction | null>(null)
  const isMounted = useRef(true)
  const isRunning = useRef(false)

  useEffect(() => {
    isMounted.current = true

    return () => {
      isMounted.current = false
    }
  }, [])

  const refresh = useCallback(async () => {
    if (userId === null) {
      setOverview(null)
      setError(null)
      return
    }

    setIsLoading(true)
    setError(null)

    try {
      const next = await getOverview(userId)

      if (isMounted.current) {
        setOverview(next)
      }
    } catch (failure) {
      if (isMounted.current) {
        setError(describeBankFailure(failure))
      }
    } finally {
      if (isMounted.current) {
        setIsLoading(false)
      }
    }
  }, [userId])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const run = useCallback(
    async (
      action: BankAction,
      command: (activeUserId: string) => Promise<BankOverview>,
      messages: ActionMessages,
    ): Promise<boolean> => {
      if (userId === null || isRunning.current) {
        return false
      }

      isRunning.current = true
      setPendingAction(action)
      setError(null)
      const notificationId = startBankNotification(messages.loading)

      try {
        const next = await command(userId)

        if (isMounted.current) {
          setOverview(next)
        }

        finishBankNotification(notificationId, 'success', messages.success)
        return true
      } catch (failure) {
        const message = describeBankFailure(failure)

        if (isMounted.current) {
          setError(message)
        }

        finishBankNotification(notificationId, 'error', message)
        return false
      } finally {
        isRunning.current = false

        if (isMounted.current) {
          setPendingAction(null)
        }
      }
    },
    [userId],
  )

  const deposit = useCallback(
    (amount: number) =>
      run('deposit', (activeUserId) => depositRegular(activeUserId, amount), {
        loading: 'Depositing…',
        success: 'Moved into regular saving',
      }),
    [run],
  )

  const withdraw = useCallback(
    (amount: number) =>
      run('withdraw', (activeUserId) => withdrawRegular(activeUserId, amount), {
        loading: 'Withdrawing…',
        success: 'Moved back to the wallet',
      }),
    [run],
  )

  const openFixedPlan = useCallback(
    (planId: string, amount: number) =>
      run('openFixed', (activeUserId) => openFixed(activeUserId, planId, amount), {
        loading: 'Opening fixed deposit…',
        success: 'Fixed deposit opened',
      }),
    [run],
  )

  const borrow = useCallback(
    (amount: number) =>
      run('borrow', (activeUserId) => borrowLoan(activeUserId, amount), {
        loading: 'Taking loan…',
        success: 'Loan credited to regular saving',
      }),
    [run],
  )

  const repay = useCallback(
    (amount: number) =>
      run('repay', (activeUserId) => repayLoan(activeUserId, amount), {
        loading: 'Repaying loan…',
        success: 'Repayment taken from regular saving',
      }),
    [run],
  )

  return {
    overview,
    isLoading,
    error,
    pendingAction,
    refresh,
    deposit,
    withdraw,
    openFixed: openFixedPlan,
    borrow,
    repay,
  }
}
