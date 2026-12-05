/**
 * Mirror of the bank DTOs in `src-tauri/src/features/bank/dto/` (ADR 0025).
 * Field-for-field; enum-like fields travel as stable strings.
 */

export type FixedPlanDto = {
  readonly id: string
  readonly label: string
  readonly dailyRatePercent: number
  readonly durationDays: number
}

export type FixedDepositDto = {
  readonly id: string
  readonly planId: string
  readonly planLabel: string
  readonly principal: number
  readonly value: number
  readonly dailyRatePercent: number
  readonly durationDays: number
  readonly startDay: string
  readonly maturityDay: string
  readonly status: string
}

export type LoanDto = {
  readonly principal: number
  readonly outstanding: number
  readonly arrears: number
  readonly dailyRatePercent: number
  readonly dailyCharge: number
  readonly startDay: string
}

export type BankOverviewDto = {
  readonly timezone: string
  readonly today: string
  readonly regularBalance: number
  readonly walletBalance: number
  readonly dailyInterest: number
  readonly loanLimit: number
  readonly plans: FixedPlanDto[]
  readonly deposits: FixedDepositDto[]
  readonly loan: LoanDto | null
}

export type UserRequestDto = {
  readonly userId: string
}

export type AmountRequestDto = {
  readonly userId: string
  readonly amount: number
}

export type OpenFixedRequestDto = {
  readonly userId: string
  readonly planId: string
  readonly amount: number
}
