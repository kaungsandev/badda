import { useEffect, useRef, type ReactNode } from 'react'
import { ArrowLeft, Coffee, House, Square } from 'lucide-react'

import { Button } from '@/components/ui/Button'

import { ActiveCup } from './ActiveCup'
import { CafeBackgroundMusic } from './CafeBackgroundMusic'
import { ShiftResult } from './ShiftResult'
import { TicketQueue } from './TicketQueue'
import { useCafeBackgroundMusic } from '../hooks/useCafeBackgroundMusic'
import { useCafeShift } from '../hooks/useCafeShift'
import { formatAmount, formatClock } from '../lib/format'
import type { Shift } from '../model/types'

type CafeScreenProps = {
  /** The signed-in account that owns the shift and receives its payout. */
  readonly userId: string
  /** Returns to the Home screen. Never ends the shift. */
  readonly onExit: () => void
}

type CafeLayoutProps = {
  readonly shift: Shift | null
  readonly isBusy: boolean
  readonly isMusicPlaying: boolean
  readonly musicVolume: number
  readonly onToggleMusic: () => void
  readonly onMusicVolumeChange: (volume: number) => void
  readonly onExit: () => void
  readonly onEndShiftEarly: () => void
  readonly children: ReactNode
}

function CafeLayout({
  shift,
  isBusy,
  isMusicPlaying,
  musicVolume,
  onToggleMusic,
  onMusicVolumeChange,
  onExit,
  onEndShiftEarly,
  children,
}: CafeLayoutProps) {
  const isRunning = shift?.status === 'running'

  return (
    <div className="flex h-[calc(100vh-7rem)] min-h-0 flex-col overflow-hidden rounded-3xl border border-border bg-card shadow-sm">
      <header className="flex flex-col gap-4 border-b border-border bg-background px-4 py-4 sm:flex-row sm:flex-wrap sm:items-center sm:justify-between sm:px-5">
        <div className="flex min-w-0 items-center gap-3">
          <div className="grid size-10 shrink-0 place-items-center rounded-xl bg-primary text-primary-foreground">
            <Coffee aria-hidden="true" className="size-5" />
          </div>
          <div className="min-w-0">
            <h1 className="font-serif text-lg font-semibold leading-tight">Café Brewer</h1>
            <p className="text-[0.68rem] text-muted-foreground">Make it right. Make their day.</p>
          </div>
        </div>

        {shift ? (
          <dl className="grid grid-cols-3 gap-1 rounded-2xl bg-muted/60 p-1.5 sm:min-w-[15rem]">
            <div className="rounded-xl px-2.5 py-1.5">
              <dt className="text-[0.58rem] font-semibold uppercase tracking-wide text-muted-foreground">
                Time left
              </dt>
              <dd className="mt-0.5 font-mono text-lg font-semibold tabular-nums leading-none">
                {formatClock(shift.remainingSeconds)}
              </dd>
            </div>
            <div className="rounded-xl border-l border-border px-2.5 py-1.5">
              <dt className="text-[0.58rem] font-semibold uppercase tracking-wide text-muted-foreground">
                Cups served
              </dt>
              <dd className="mt-0.5 text-sm font-semibold tabular-nums">
                {shift.served} / {shift.target}
              </dd>
            </div>
            <div className="rounded-xl border-l border-border px-2.5 py-1.5">
              <dt className="text-[0.58rem] font-semibold uppercase tracking-wide text-muted-foreground">
                Payout
              </dt>
              <dd className="mt-0.5 text-sm font-semibold tabular-nums">
                {formatAmount(shift.payout)}
              </dd>
            </div>
          </dl>
        ) : null}

        <div className="flex flex-wrap items-center gap-2">
          <CafeBackgroundMusic
            isPlaying={isMusicPlaying}
            volume={musicVolume}
            onToggle={onToggleMusic}
            onVolumeChange={onMusicVolumeChange}
          />
          <span
            className={`rounded-full px-3 py-1.5 text-[0.68rem] font-semibold ${
              isRunning ? 'bg-primary/10 text-primary' : 'bg-secondary text-secondary-foreground'
            }`}
          >
            {isRunning ? 'Playing' : shift ? 'Shift complete' : 'Ready to open'}
          </span>
          <Button type="button" variant="outline" onClick={onExit}>
            <ArrowLeft aria-hidden="true" />
            Home
          </Button>
          {isRunning ? (
            <Button
              type="button"
              variant="outline"
              disabled={isBusy}
              onClick={onEndShiftEarly}
            >
              <Square aria-hidden="true" />
              End shift early
            </Button>
          ) : null}
        </div>
      </header>

      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-hidden p-3 sm:p-4">
        {children}
      </div>
    </div>
  )
}

/**
 * The cafe part-time job, shown in place of the Home content.
 *
 * Opening the screen starts a shift when none is running or the previous one
 * has closed, so orders begin arriving immediately. The shift lives in the
 * core and belongs to `userId`; its payout is credited to that account's
 * wallet when it closes (ADR 0015). Closing the screen leaves it running and
 * reopening shows it again. Every command returns the new snapshot; a rejection
 * is announced through Ding and leaves the current step in place.
 */
export function CafeScreen({ userId, onExit }: CafeScreenProps) {
  const {
    menu,
    shift,
    isLoading,
    isBusy,
    startShift,
    acceptOrder,
    placeComponent,
    endShiftEarly,
    reload,
  } = useCafeShift(userId)

  const {
    isPlaying: isMusicPlaying,
    volume: musicVolume,
    toggle: toggleMusic,
    setVolume: setMusicVolume,
  } = useCafeBackgroundMusic()
  const autoStarted = useRef(false)

  useEffect(() => {
    if (isLoading || menu === null || autoStarted.current) {
      return
    }

    autoStarted.current = true

    if (shift === null || shift.status === 'finished') {
      void startShift()
    }
  }, [isLoading, menu, shift, startShift])

  if (isLoading) {
    return (
      <CafeLayout
        shift={null}
        isBusy={isBusy}
        isMusicPlaying={isMusicPlaying}
        musicVolume={musicVolume}
        onToggleMusic={toggleMusic}
        onMusicVolumeChange={setMusicVolume}
        onExit={onExit}
        onEndShiftEarly={() => void endShiftEarly()}
      >
        <div
          aria-label="Cafe"
          aria-busy="true"
          className="grid min-h-72 flex-1 place-items-center text-sm text-muted-foreground"
        >
          Opening the cafe…
        </div>
      </CafeLayout>
    )
  }

  if (menu === null) {
    return (
      <CafeLayout
        shift={null}
        isBusy={isBusy}
        isMusicPlaying={isMusicPlaying}
        musicVolume={musicVolume}
        onToggleMusic={toggleMusic}
        onMusicVolumeChange={setMusicVolume}
        onExit={onExit}
        onEndShiftEarly={() => void endShiftEarly()}
      >
        <section
          aria-label="Cafe"
          className="grid flex-1 place-items-center rounded-2xl bg-muted/40 p-6"
        >
          <div className="grid max-w-md justify-items-center gap-4 text-center">
            <div className="grid size-14 place-items-center rounded-2xl bg-primary/10 text-primary">
              <Coffee aria-hidden="true" className="size-6" />
            </div>
            <div>
              <h2 className="font-serif text-xl font-semibold">The counter is closed</h2>
            </div>
            <div className="flex flex-wrap justify-center gap-2">
              <Button type="button" onClick={() => void reload()}>
                Try again
              </Button>
              <Button type="button" variant="outline" onClick={onExit}>
                <House aria-hidden="true" />
                Back to Home
              </Button>
            </div>
          </div>
        </section>
      </CafeLayout>
    )
  }

  if (shift === null) {
    return (
      <CafeLayout
        shift={null}
        isBusy={isBusy}
        isMusicPlaying={isMusicPlaying}
        musicVolume={musicVolume}
        onToggleMusic={toggleMusic}
        onMusicVolumeChange={setMusicVolume}
        onExit={onExit}
        onEndShiftEarly={() => void endShiftEarly()}
      >
        <section
          aria-label="Cafe"
          className="grid flex-1 place-items-center rounded-2xl bg-muted/40 p-6"
        >
          <div className="grid max-w-md justify-items-center gap-4 text-center">
            <div className="grid size-14 place-items-center rounded-2xl bg-primary/10 text-primary">
              <Coffee aria-hidden="true" className="size-6" />
            </div>
            <div>
              <h2 className="font-serif text-2xl font-semibold">Ready when you are</h2>
              <p className="mt-2 text-sm text-muted-foreground">
                A ten-minute shift behind the counter. Serve 50 cups to earn the full payout.
              </p>
            </div>
            <div className="flex flex-wrap justify-center gap-2">
              <Button type="button" disabled={isBusy} onClick={() => void startShift()}>
                <Coffee aria-hidden="true" />
                Start shift
              </Button>
              <Button type="button" variant="outline" onClick={onExit}>
                <House aria-hidden="true" />
                Back to Home
              </Button>
            </div>
          </div>
        </section>
      </CafeLayout>
    )
  }

  if (shift.status === 'finished') {
    return (
      <CafeLayout
        shift={shift}
        isBusy={isBusy}
        isMusicPlaying={isMusicPlaying}
        musicVolume={musicVolume}
        onToggleMusic={toggleMusic}
        onMusicVolumeChange={setMusicVolume}
        onExit={onExit}
        onEndShiftEarly={() => void endShiftEarly()}
      >
        <div className="grid flex-1 place-items-center">
          <ShiftResult shift={shift} isBusy={isBusy} onStart={() => void startShift()} />
        </div>
      </CafeLayout>
    )
  }

  return (
    <CafeLayout
      shift={shift}
      isBusy={isBusy}
      isMusicPlaying={isMusicPlaying}
      musicVolume={musicVolume}
      onToggleMusic={toggleMusic}
      onMusicVolumeChange={setMusicVolume}
      onExit={onExit}
      onEndShiftEarly={() => void endShiftEarly()}
    >
      <div className="grid min-h-0 flex-1 gap-4 overflow-hidden lg:grid-cols-[14rem_minmax(0,1fr)]">
        <TicketQueue
          tickets={shift.waiting}
          active={shift.active}
          isBusy={isBusy}
          served={shift.served}
          target={shift.target}
          onAccept={(orderId) => void acceptOrder(orderId)}
        />
        <ActiveCup
          menu={menu}
          active={shift.active}
          isBusy={isBusy}
          onPlaceComponent={(step, optionId) => void placeComponent(step, optionId)}
          onServe={() => void placeComponent('serve')}
        />
      </div>
    </CafeLayout>
  )
}
