import { useCallback, useEffect, useRef, useState } from 'react'

import {
  abandonShift,
  acceptOrder as acceptOrderCommand,
  addComponent,
  getMenu,
  getShift,
  isWrongComponent,
  startShift as startShiftCommand,
} from '../api/client'
import { notifyCafeFailure, notifyShiftFinished, notifyWrongOption } from '../lib/notifications'
import { describeFailure } from '../model/failure'
import type { BuildStep, Menu, Shift } from '../model/types'

/**
 * How often the board re-reads the shift. The countdown is server time
 * (`remainingSeconds`), so one poll per second is also the clock tick.
 */
const POLL_INTERVAL_MS = 1000

/**
 * Application service of the cafe screen.
 *
 * Loads the catalogue and the current shift once, then keeps a running shift
 * fresh by polling `cafe.get_shift`. Every command returns the new snapshot and
 * replaces the board; a rejection is announced through Ding and leaves the
 * snapshot unchanged.
 *
 * Leaving the screen only stops the polling: the shift runs on in the core and
 * is shown again when the screen is reopened. When the board observes the
 * running → finished transition it shows one short summary notification with
 * the cups served and the payout the wallet was credited.
 */
export function useCafeShift(userId: string) {
  const [menu, setMenu] = useState<Menu | null>(null)
  const [shift, setShift] = useState<Shift | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [isBusy, setIsBusy] = useState(false)
  const isCommandRunning = useRef(false)
  const commandGeneration = useRef(0)
  const previousStatus = useRef<Shift['status'] | null>(null)

  const reload = useCallback(async () => {
    setIsLoading(true)

    try {
      const [catalogue, current] = await Promise.all([getMenu(), getShift()])
      setMenu(catalogue)
      setShift(current)
    } catch (error) {
      notifyCafeFailure(describeFailure(error))
    } finally {
      setIsLoading(false)
    }
  }, [])

  useEffect(() => {
    void reload()
  }, [reload])

  const status = shift?.status ?? null

  useEffect(() => {
    if (status !== 'running') {
      return
    }

    const timer = window.setInterval(() => {
      if (isCommandRunning.current) {
        return
      }

      const generation = commandGeneration.current

      void getShift()
        .then((next) => {
          if (
            next !== null &&
            !isCommandRunning.current &&
            commandGeneration.current === generation
          ) {
            setShift(next)
          }
        })
        .catch(() => {
          // A missed poll is retried on the next tick; the board keeps its
          // last snapshot instead of showing a failure for one slow read.
        })
    }, POLL_INTERVAL_MS)

    return () => {
      window.clearInterval(timer)
    }
  }, [status])

  useEffect(() => {
    if (shift === null) {
      previousStatus.current = null
      return
    }

    const wasRunning = previousStatus.current === 'running'
    previousStatus.current = shift.status

    if (wasRunning && shift.status === 'finished') {
      notifyShiftFinished(shift.served, shift.payout)
    }
  }, [shift])

  const run = useCallback(async (command: () => Promise<Shift | null>) => {
    if (isCommandRunning.current) {
      return
    }

    isCommandRunning.current = true
    commandGeneration.current += 1
    setIsBusy(true)

    try {
      const next = await command()

      if (next !== null) {
        setShift(next)
      }
    } catch (error) {
      if (isWrongComponent(error)) {
        notifyWrongOption()
      } else {
        notifyCafeFailure(describeFailure(error))
      }
    } finally {
      isCommandRunning.current = false
      setIsBusy(false)
    }
  }, [])

  const startShift = useCallback(() => run(() => startShiftCommand(userId)), [run, userId])

  const acceptOrder = useCallback(
    (orderId: number) => run(() => acceptOrderCommand(orderId)),
    [run],
  )

  const placeComponent = useCallback(
    (step: BuildStep, optionId?: string) => run(() => addComponent(step, optionId)),
    [run],
  )

  const endShiftEarly = useCallback(() => run(() => abandonShift()), [run])

  return {
    menu,
    shift,
    isLoading,
    isBusy,
    startShift,
    acceptOrder,
    placeComponent,
    endShiftEarly,
    reload,
  }
}
