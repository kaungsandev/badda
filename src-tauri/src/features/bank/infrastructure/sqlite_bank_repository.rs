use std::sync::{Arc, Mutex, MutexGuard};

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};

use crate::core::error::AppError;
use crate::core::result::AppResult;

use crate::features::bank::domain::{
    BankAccount, BankRepository, BankSnapshot, DepositStatus, FixedDeposit, Loan, LoanStatus,
};

const DAY_FORMAT: &str = "%Y-%m-%d";

/// SQLite implementation of `BankRepository` (ADR 0025).
///
/// One connection, opened at boot, shared behind a mutex: the bank is the only
/// writer of its three tables. No SQL exists outside this file and
/// `database.rs`.
pub struct SqliteBankRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteBankRepository {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection: Arc::new(Mutex::new(connection)),
        }
    }

    fn connection(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(|error| {
            tracing::error!(%error, "bank database lock is poisoned");
            AppError::StorageUnavailable
        })
    }
}

impl BankRepository for SqliteBankRepository {
    fn ensure_account(&self, user_id: &str, today: NaiveDate) -> AppResult<()> {
        let connection = self.connection()?;

        connection
            .execute(
                "INSERT OR IGNORE INTO bank_accounts
                   (user_id, regular_balance, last_accrual_day)
                 VALUES (?1, 0, ?2)",
                params![user_id, format_day(today)],
            )
            .map_err(|error| {
                tracing::error!(%error, "bank account could not be created");
                AppError::StorageUnavailable
            })?;

        Ok(())
    }

    fn load(&self, user_id: &str) -> AppResult<BankSnapshot> {
        let connection = self.connection()?;

        let account = connection
            .query_row(
                "SELECT regular_balance, last_accrual_day
                 FROM bank_accounts WHERE user_id = ?1",
                [user_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                    ))
                },
            )
            .optional()
            .map_err(|error| {
                tracing::error!(%error, "bank account could not be read");
                AppError::StorageUnavailable
            })?;

        let account = match account {
            Some((balance, last_day)) => BankAccount::new(
                to_u64(balance)?,
                parse_day(&last_day)?,
            ),
            None => {
                tracing::error!("bank account row is missing after it was ensured");
                return Err(AppError::StorageUnavailable);
            }
        };

        let deposits = read_deposits(&connection, user_id)?;
        let loan = read_active_loan(&connection, user_id)?;

        Ok(BankSnapshot {
            account,
            deposits,
            loan,
        })
    }

    fn save(&self, user_id: &str, snapshot: &BankSnapshot) -> AppResult<()> {
        let connection = self.connection()?;
        let transaction = connection.unchecked_transaction().map_err(|error| {
            tracing::error!(%error, "bank transaction could not be started");
            AppError::StorageUnavailable
        })?;

        transaction
            .execute(
                "INSERT INTO bank_accounts (user_id, regular_balance, last_accrual_day)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(user_id) DO UPDATE SET
                   regular_balance = excluded.regular_balance,
                   last_accrual_day = excluded.last_accrual_day",
                params![
                    user_id,
                    to_i64(snapshot.account.balance)?,
                    format_day(snapshot.account.last_accrual_day)
                ],
            )
            .map_err(|error| {
                tracing::error!(%error, "bank account could not be written");
                AppError::StorageUnavailable
            })?;

        for deposit in &snapshot.deposits {
            transaction
                .execute(
                    "INSERT INTO bank_fixed_deposits
                       (id, user_id, plan_id, plan_label, principal, value,
                        daily_rate_bps, duration_days, start_day, maturity_day,
                        last_applied_day, status)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                     ON CONFLICT(id) DO UPDATE SET
                       plan_id = excluded.plan_id,
                       plan_label = excluded.plan_label,
                       principal = excluded.principal,
                       value = excluded.value,
                       daily_rate_bps = excluded.daily_rate_bps,
                       duration_days = excluded.duration_days,
                       start_day = excluded.start_day,
                       maturity_day = excluded.maturity_day,
                       last_applied_day = excluded.last_applied_day,
                       status = excluded.status",
                    params![
                        deposit.id,
                        user_id,
                        deposit.plan_id,
                        deposit.plan_label,
                        to_i64(deposit.principal)?,
                        to_i64(deposit.value)?,
                        i64::from(deposit.daily_rate_bps),
                        i64::from(deposit.duration_days),
                        format_day(deposit.start_day),
                        format_day(deposit.maturity_day),
                        format_day(deposit.last_applied_day),
                        deposit.status.as_str()
                    ],
                )
                .map_err(|error| {
                    tracing::error!(%error, "fixed deposit could not be written");
                    AppError::StorageUnavailable
                })?;
        }

        if let Some(loan) = snapshot.loan.as_ref() {
            transaction
                .execute(
                    "INSERT INTO bank_loans
                       (id, user_id, principal, outstanding, daily_rate_bps,
                        arrears, start_day, last_charge_day, status)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                     ON CONFLICT(id) DO UPDATE SET
                       principal = excluded.principal,
                       outstanding = excluded.outstanding,
                       daily_rate_bps = excluded.daily_rate_bps,
                       arrears = excluded.arrears,
                       start_day = excluded.start_day,
                       last_charge_day = excluded.last_charge_day,
                       status = excluded.status",
                    params![
                        loan.id,
                        user_id,
                        to_i64(loan.principal)?,
                        to_i64(loan.outstanding)?,
                        i64::from(loan.daily_rate_bps),
                        to_i64(loan.arrears)?,
                        format_day(loan.start_day),
                        format_day(loan.last_charge_day),
                        loan.status.as_str()
                    ],
                )
                .map_err(|error| {
                    tracing::error!(%error, "loan could not be written");
                    AppError::StorageUnavailable
                })?;
        }

        transaction.commit().map_err(|error| {
            tracing::error!(%error, "bank transaction could not be committed");
            AppError::StorageUnavailable
        })?;

        Ok(())
    }
}

fn read_deposits(connection: &Connection, user_id: &str) -> AppResult<Vec<FixedDeposit>> {
    let mut statement = connection
        .prepare(
            "SELECT id, plan_id, plan_label, principal, value, daily_rate_bps,
                    duration_days, start_day, maturity_day, last_applied_day, status
             FROM bank_fixed_deposits
             WHERE user_id = ?1
             ORDER BY start_day ASC, id ASC",
        )
        .map_err(|error| {
            tracing::error!(%error, "fixed deposits could not be prepared");
            AppError::StorageUnavailable
        })?;

    let rows = statement
        .query_map([user_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, String>(9)?,
                row.get::<_, String>(10)?,
            ))
        })
        .map_err(|error| {
            tracing::error!(%error, "fixed deposits could not be read");
            AppError::StorageUnavailable
        })?;

    let mut deposits = Vec::new();

    for row in rows {
        let (
            id,
            plan_id,
            plan_label,
            principal,
            value,
            daily_rate_bps,
            duration_days,
            start_day,
            maturity_day,
            last_applied_day,
            status,
        ) = row.map_err(|error| {
            tracing::error!(%error, "fixed deposit row could not be read");
            AppError::StorageUnavailable
        })?;

        deposits.push(FixedDeposit {
            id,
            plan_id,
            plan_label,
            principal: to_u64(principal)?,
            value: to_u64(value)?,
            daily_rate_bps: to_u32(daily_rate_bps)?,
            duration_days: to_u32(duration_days)?,
            start_day: parse_day(&start_day)?,
            maturity_day: parse_day(&maturity_day)?,
            last_applied_day: parse_day(&last_applied_day)?,
            status: DepositStatus::parse(&status).ok_or_else(|| {
                tracing::error!(%status, "stored deposit status is not known");
                AppError::StorageUnavailable
            })?,
        });
    }

    Ok(deposits)
}

fn read_active_loan(connection: &Connection, user_id: &str) -> AppResult<Option<Loan>> {
    let row = connection
        .query_row(
            "SELECT id, principal, outstanding, daily_rate_bps, arrears,
                    start_day, last_charge_day, status
             FROM bank_loans
             WHERE user_id = ?1 AND status = 'active'
             ORDER BY start_day DESC
             LIMIT 1",
            [user_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                ))
            },
        )
        .optional()
        .map_err(|error| {
            tracing::error!(%error, "active loan could not be read");
            AppError::StorageUnavailable
        })?;

    match row {
        Some((
            id,
            principal,
            outstanding,
            daily_rate_bps,
            arrears,
            start_day,
            last_charge_day,
            status,
        )) => Ok(Some(Loan {
            id,
            principal: to_u64(principal)?,
            outstanding: to_u64(outstanding)?,
            daily_rate_bps: to_u32(daily_rate_bps)?,
            arrears: to_u64(arrears)?,
            start_day: parse_day(&start_day)?,
            last_charge_day: parse_day(&last_charge_day)?,
            status: LoanStatus::parse(&status).ok_or_else(|| {
                tracing::error!(%status, "stored loan status is not known");
                AppError::StorageUnavailable
            })?,
        })),
        None => Ok(None),
    }
}

fn format_day(day: NaiveDate) -> String {
    day.format(DAY_FORMAT).to_string()
}

fn parse_day(raw: &str) -> AppResult<NaiveDate> {
    NaiveDate::parse_from_str(raw, DAY_FORMAT).map_err(|error| {
        tracing::error!(%error, "stored bank day is not a valid date");
        AppError::StorageUnavailable
    })
}

fn to_i64(value: u64) -> AppResult<i64> {
    i64::try_from(value).map_err(|error| {
        tracing::error!(%error, "bank amount does not fit the database integer");
        AppError::StorageUnavailable
    })
}

fn to_u64(value: i64) -> AppResult<u64> {
    u64::try_from(value).map_err(|error| {
        tracing::error!(%error, "stored bank amount is not a non-negative integer");
        AppError::StorageUnavailable
    })
}

fn to_u32(value: i64) -> AppResult<u32> {
    u32::try_from(value).map_err(|error| {
        tracing::error!(%error, "stored bank rate or duration is not a non-negative integer");
        AppError::StorageUnavailable
    })
}
