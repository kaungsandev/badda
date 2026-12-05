/**
 * Bank view types. The DTO shape is the wire contract; these are what the UI
 * renders after the gateway maps them (ADR 0025).
 */

export type DepositStatus = 'open' | 'matured'

export type FixedPlan = {
  readonly id: string
  readonly label: string
  readonly dailyRatePercent: number
  readonly durationDays: number
}

export type FixedDeposit = {
  readonly id: string
  readonly planId: string
  readonly planLabel: string
  readonly principal: number
  readonly value: number
  readonly dailyRatePercent: number
  readonly durationDays: number
  readonly startDay: string
  readonly maturityDay: string
  readonly status: DepositStatus
}

export type Loan = {
  readonly principal: number
  readonly outstanding: number
  readonly arrears: number
  readonly dailyRatePercent: number
  readonly dailyCharge: number
  readonly startDay: string
}

export type BankOverview = {
  readonly timezone: string
  readonly today: string
  readonly regularBalance: number
  readonly walletBalance: number
  readonly dailyInterest: number
  readonly loanLimit: number
  readonly plans: FixedPlan[]
  readonly deposits: FixedDeposit[]
  readonly loan: Loan | null
}

/** Which command the bank screen is currently waiting for. */
export type BankAction =
  | 'deposit'
  | 'withdraw'
  | 'openFixed'
  | 'borrow'
  | 'repay'
