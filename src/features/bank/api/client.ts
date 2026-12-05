import { invokeCommand } from '@/lib/ipc'

import type {
  BankOverview,
  DepositStatus,
  FixedDeposit,
  FixedPlan,
  Loan,
} from '../model/types'
import type {
  AmountRequestDto,
  BankOverviewDto,
  FixedDepositDto,
  FixedPlanDto,
  LoanDto,
  OpenFixedRequestDto,
  UserRequestDto,
} from './types'

/** Command ids of the `bank` feature (ADR 0025). */
export const BANK_COMMANDS = {
  getOverview: 'bank.get_overview',
  depositRegular: 'bank.deposit_regular',
  withdrawRegular: 'bank.withdraw_regular',
  openFixed: 'bank.open_fixed',
  borrowLoan: 'bank.borrow_loan',
  repayLoan: 'bank.repay_loan',
} as const

function toDepositStatus(raw: string): DepositStatus {
  return raw === 'matured' ? 'matured' : 'open'
}

function toFixedPlan(dto: FixedPlanDto): FixedPlan {
  return {
    id: dto.id,
    label: dto.label,
    dailyRatePercent: dto.dailyRatePercent,
    durationDays: dto.durationDays,
  }
}

function toFixedDeposit(dto: FixedDepositDto): FixedDeposit {
  return {
    id: dto.id,
    planId: dto.planId,
    planLabel: dto.planLabel,
    principal: dto.principal,
    value: dto.value,
    dailyRatePercent: dto.dailyRatePercent,
    durationDays: dto.durationDays,
    startDay: dto.startDay,
    maturityDay: dto.maturityDay,
    status: toDepositStatus(dto.status),
  }
}

function toLoan(dto: LoanDto): Loan {
  return {
    principal: dto.principal,
    outstanding: dto.outstanding,
    arrears: dto.arrears,
    dailyRatePercent: dto.dailyRatePercent,
    dailyCharge: dto.dailyCharge,
    startDay: dto.startDay,
  }
}

function toOverview(dto: BankOverviewDto): BankOverview {
  return {
    timezone: dto.timezone,
    today: dto.today,
    regularBalance: dto.regularBalance,
    walletBalance: dto.walletBalance,
    dailyInterest: dto.dailyInterest,
    loanLimit: dto.loanLimit,
    plans: dto.plans.map(toFixedPlan),
    deposits: dto.deposits.map(toFixedDeposit),
    loan: dto.loan === null ? null : toLoan(dto.loan),
  }
}

/** The fresh bank state, after every missed local midnight was applied. */
export async function getOverview(userId: string): Promise<BankOverview> {
  const request: UserRequestDto = { userId }
  const overview = await invokeCommand<BankOverviewDto>(BANK_COMMANDS.getOverview, {
    request,
  })

  return toOverview(overview)
}

export async function depositRegular(userId: string, amount: number): Promise<BankOverview> {
  const request: AmountRequestDto = { userId, amount }
  const overview = await invokeCommand<BankOverviewDto>(BANK_COMMANDS.depositRegular, {
    request,
  })

  return toOverview(overview)
}

export async function withdrawRegular(userId: string, amount: number): Promise<BankOverview> {
  const request: AmountRequestDto = { userId, amount }
  const overview = await invokeCommand<BankOverviewDto>(BANK_COMMANDS.withdrawRegular, {
    request,
  })

  return toOverview(overview)
}

export async function openFixed(
  userId: string,
  planId: string,
  amount: number,
): Promise<BankOverview> {
  const request: OpenFixedRequestDto = { userId, planId, amount }
  const overview = await invokeCommand<BankOverviewDto>(BANK_COMMANDS.openFixed, {
    request,
  })

  return toOverview(overview)
}

export async function borrowLoan(userId: string, amount: number): Promise<BankOverview> {
  const request: AmountRequestDto = { userId, amount }
  const overview = await invokeCommand<BankOverviewDto>(BANK_COMMANDS.borrowLoan, {
    request,
  })

  return toOverview(overview)
}

export async function repayLoan(userId: string, amount: number): Promise<BankOverview> {
  const request: AmountRequestDto = { userId, amount }
  const overview = await invokeCommand<BankOverviewDto>(BANK_COMMANDS.repayLoan, {
    request,
  })

  return toOverview(overview)
}
