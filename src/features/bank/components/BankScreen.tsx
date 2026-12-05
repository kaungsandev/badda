import { useState } from 'react'
import { Landmark } from 'lucide-react'

import { Button } from '@/components/ui/Button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/Card'
import { Input } from '@/components/ui/Input'
import { Label } from '@/components/ui/Label'
import type { ScreenProps } from '@/types/navigation'

import { useBank } from '../hooks/useBank'
import { formatAmount, formatDay } from '../lib/format'
import { toAmount } from '../model/amount'
import type { BankOverview, FixedDeposit, FixedPlan, Loan } from '../model/types'

type SummaryItemProps = {
  readonly label: string
  readonly value: string
  readonly hint?: string
}

function SummaryItem({ label, value, hint }: SummaryItemProps) {
  return (
    <div className="rounded-xl border border-border bg-card p-4">
      <p className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
        {label}
      </p>
      <p className="mt-1 font-mono text-xl font-semibold tabular-nums">{value}</p>
      {hint ? <p className="mt-1 text-xs text-muted-foreground">{hint}</p> : null}
    </div>
  )
}

type RegularSavingCardProps = {
  readonly overview: BankOverview
  readonly disabled: boolean
  readonly onDeposit: (amount: number) => Promise<boolean>
  readonly onWithdraw: (amount: number) => Promise<boolean>
}

/** Wallet ↔ regular saving. The amount stays in one box for both directions. */
function RegularSavingCard({
  overview,
  disabled,
  onDeposit,
  onWithdraw,
}: RegularSavingCardProps) {
  const [amount, setAmount] = useState('')
  const parsed = toAmount(amount)
  const canSubmit = parsed > 0 && !disabled

  async function submit(action: (value: number) => Promise<boolean>) {
    if (!canSubmit) {
      return
    }

    if (await action(parsed)) {
      setAmount('')
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">Regular saving</CardTitle>
        <CardDescription>
          Earns {formatAmount(overview.dailyInterest)} at each local midnight. The interest is
          added to the balance, so the next day earns on it too.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4">
        <div className="grid grid-cols-2 gap-3">
          <SummaryItem label="Regular saving" value={formatAmount(overview.regularBalance)} />
          <SummaryItem label="Wallet" value={formatAmount(overview.walletBalance)} />
        </div>

        <div className="grid gap-2">
          <Label htmlFor="regular-amount">Amount</Label>
          <Input
            id="regular-amount"
            type="number"
            inputMode="numeric"
            min={1}
            step={1}
            placeholder="0"
            value={amount}
            disabled={disabled}
            className="font-mono tabular-nums"
            onChange={(event) => setAmount(event.target.value)}
          />
        </div>

        <div className="flex flex-wrap gap-2">
          <Button
            type="button"
            disabled={!canSubmit}
            onClick={() => void submit(onDeposit)}
          >
            Deposit from wallet
          </Button>
          <Button
            type="button"
            variant="outline"
            disabled={!canSubmit}
            onClick={() => void submit(onWithdraw)}
          >
            Withdraw to wallet
          </Button>
        </div>
      </CardContent>
    </Card>
  )
}

type FixedPlanCardProps = {
  readonly plan: FixedPlan
  readonly disabled: boolean
  readonly onOpen: (planId: string, amount: number) => Promise<boolean>
}

/** One plan from the catalogue, with its own amount box and open button. */
function FixedPlanCard({ plan, disabled, onOpen }: FixedPlanCardProps) {
  const [amount, setAmount] = useState('')
  const parsed = toAmount(amount)
  const canSubmit = parsed > 0 && !disabled

  async function submit() {
    if (!canSubmit) {
      return
    }

    if (await onOpen(plan.id, parsed)) {
      setAmount('')
    }
  }

  return (
    <div className="grid gap-3 rounded-xl border border-border bg-background p-4">
      <div>
        <p className="font-semibold">{plan.label}</p>
        <p className="text-sm text-muted-foreground">
          {plan.dailyRatePercent}% per day for {plan.durationDays} days, compounded daily.
        </p>
      </div>
      <div className="grid gap-2">
        <Label htmlFor={`fixed-amount-${plan.id}`}>Amount</Label>
        <Input
          id={`fixed-amount-${plan.id}`}
          type="number"
          inputMode="numeric"
          min={1}
          step={1}
          placeholder="0"
          value={amount}
          disabled={disabled}
          className="font-mono tabular-nums"
          onChange={(event) => setAmount(event.target.value)}
        />
      </div>
      <Button type="button" disabled={!canSubmit} onClick={() => void submit()}>
        Open deposit
      </Button>
    </div>
  )
}

function DepositRow({ deposit }: { readonly deposit: FixedDeposit }) {
  const isOpen = deposit.status === 'open'

  return (
    <li className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-border bg-background p-4">
      <div className="min-w-0">
        <p className="font-medium">{deposit.planLabel}</p>
        <p className="text-xs text-muted-foreground">
          {deposit.dailyRatePercent}% per day · started {formatDay(deposit.startDay)} · matures{' '}
          {formatDay(deposit.maturityDay)}
        </p>
        <p className="text-xs text-muted-foreground">
          Principal {formatAmount(deposit.principal)}
        </p>
      </div>
      <div className="flex items-center gap-3">
        <div className="text-right">
          <p className="text-xs text-muted-foreground">Value</p>
          <p className="font-mono text-sm font-semibold tabular-nums">
            {formatAmount(deposit.value)}
          </p>
        </div>
        <span className="rounded-full bg-secondary px-2.5 py-1 text-xs font-medium text-secondary-foreground">
          {isOpen ? 'Open' : 'Matured'}
        </span>
      </div>
    </li>
  )
}

type LoanCardProps = {
  readonly loan: Loan | null
  readonly loanLimit: number
  readonly disabled: boolean
  readonly onBorrow: (amount: number) => Promise<boolean>
  readonly onRepay: (amount: number) => Promise<boolean>
}

/** Borrowing against the regular saving, or repaying the active loan. */
function LoanCard({ loan, loanLimit, disabled, onBorrow, onRepay }: LoanCardProps) {
  const [amount, setAmount] = useState('')
  const parsed = toAmount(amount)
  const canSubmit = parsed > 0 && !disabled

  async function submit(action: (value: number) => Promise<boolean>) {
    if (!canSubmit) {
      return
    }

    if (await action(parsed)) {
      setAmount('')
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">Loan</CardTitle>
        <CardDescription>
          Borrow up to {formatAmount(loanLimit)} against the regular saving. The daily charge is
          taken from the regular saving at each local midnight. One loan at a time.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4">
        {loan === null ? (
          <>
            <p className="text-sm text-muted-foreground">No active loan.</p>
            <div className="grid gap-2">
              <Label htmlFor="loan-borrow-amount">Amount to borrow</Label>
              <Input
                id="loan-borrow-amount"
                type="number"
                inputMode="numeric"
                min={1}
                step={1}
                placeholder="0"
                value={amount}
                disabled={disabled || loanLimit === 0}
                className="font-mono tabular-nums"
                onChange={(event) => setAmount(event.target.value)}
              />
            </div>
            <Button
              type="button"
              disabled={!canSubmit || loanLimit === 0}
              onClick={() => void submit(onBorrow)}
            >
              Borrow
            </Button>
          </>
        ) : (
          <>
            <div className="grid grid-cols-2 gap-3">
              <SummaryItem label="Outstanding" value={formatAmount(loan.outstanding)} />
              <SummaryItem label="Daily charge" value={formatAmount(loan.dailyCharge)} />
              <SummaryItem label="Principal" value={formatAmount(loan.principal)} />
              <SummaryItem label="Arrears" value={formatAmount(loan.arrears)} />
            </div>
            <p className="text-xs text-muted-foreground">
              Started {formatDay(loan.startDay)}. Interest is {loan.dailyRatePercent}% of the
              outstanding principal per day. Repayments pay arrears first, then the principal.
            </p>
            <div className="grid gap-2">
              <Label htmlFor="loan-repay-amount">Amount to repay</Label>
              <Input
                id="loan-repay-amount"
                type="number"
                inputMode="numeric"
                min={1}
                step={1}
                placeholder="0"
                value={amount}
                disabled={disabled}
                className="font-mono tabular-nums"
                onChange={(event) => setAmount(event.target.value)}
              />
            </div>
            <Button
              type="button"
              variant="outline"
              disabled={!canSubmit}
              onClick={() => void submit(onRepay)}
            >
              Repay from regular saving
            </Button>
          </>
        )}
      </CardContent>
    </Card>
  )
}

/**
 * Bank screen (ADR 0025). Presentation only: it renders the overview the hook
 * loaded and forwards whole-Kyat amounts. No interest, charge or limit is
 * computed here.
 */
export function BankScreen({ user }: ScreenProps) {
  const {
    overview,
    isLoading,
    error,
    pendingAction,
    refresh,
    deposit,
    withdraw,
    openFixed,
    borrow,
    repay,
  } = useBank(user?.id ?? null)

  const isBusy = isLoading || pendingAction !== null

  return (
    <section aria-labelledby="bank-title" className="grid gap-6">
      <header className="grid gap-1">
        <h1 id="bank-title" className="flex items-center gap-2 text-xl font-semibold">
          <Landmark aria-hidden="true" className="size-5" />
          Bank
        </h1>
        <p className="text-sm text-muted-foreground">
          Save for a daily return, lock a fixed deposit, or borrow against your regular saving.
        </p>
        {overview !== null ? (
          <p className="text-xs text-muted-foreground">
            Local day {formatDay(overview.today)} · {overview.timezone}
          </p>
        ) : null}
      </header>

      {error !== null ? (
        <p role="alert" className="rounded-xl border border-destructive/40 bg-card p-3 text-sm text-destructive">
          {error}
        </p>
      ) : null}

      {user === null ? (
        <p className="rounded-xl border border-border bg-card p-8 text-center text-sm text-muted-foreground">
          Sign in to open the bank.
        </p>
      ) : isLoading && overview === null ? (
        <div
          role="status"
          aria-busy="true"
          className="py-12 text-center text-sm text-muted-foreground"
        >
          Loading the bank...
        </div>
      ) : overview === null ? (
        <div className="grid justify-items-center gap-3 rounded-xl border border-border bg-card p-8 text-center">
          <p className="text-sm text-muted-foreground">The bank could not be loaded.</p>
          <Button type="button" variant="outline" onClick={() => void refresh()}>
            Try again
          </Button>
        </div>
      ) : (
        <>
          <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
            <SummaryItem label="Wallet" value={formatAmount(overview.walletBalance)} />
            <SummaryItem label="Regular saving" value={formatAmount(overview.regularBalance)} />
            <SummaryItem label="Daily interest" value={formatAmount(overview.dailyInterest)} />
            <SummaryItem label="Loan limit" value={formatAmount(overview.loanLimit)} />
          </div>

          <RegularSavingCard
            overview={overview}
            disabled={isBusy}
            onDeposit={deposit}
            onWithdraw={withdraw}
          />

          <Card>
            <CardHeader>
              <CardTitle className="text-base">Fixed saving</CardTitle>
              <CardDescription>
                Deposit from the wallet. The terms are fixed when the deposit opens; at maturity the
                value returns to the regular saving.
              </CardDescription>
            </CardHeader>
            <CardContent className="grid gap-4">
              <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
                {overview.plans.map((plan) => (
                  <FixedPlanCard
                    key={plan.id}
                    plan={plan}
                    disabled={isBusy}
                    onOpen={openFixed}
                  />
                ))}
              </div>

              <div className="grid gap-2">
                <h3 className="text-sm font-semibold">Your deposits</h3>
                {overview.deposits.length === 0 ? (
                  <p className="text-sm text-muted-foreground">No fixed deposits yet.</p>
                ) : (
                  <ul aria-label="Fixed deposits" className="grid gap-2">
                    {overview.deposits.map((depositRow) => (
                      <DepositRow key={depositRow.id} deposit={depositRow} />
                    ))}
                  </ul>
                )}
              </div>
            </CardContent>
          </Card>

          <LoanCard
            loan={overview.loan}
            loanLimit={overview.loanLimit}
            disabled={isBusy}
            onBorrow={borrow}
            onRepay={repay}
          />
        </>
      )}
    </section>
  )
}
