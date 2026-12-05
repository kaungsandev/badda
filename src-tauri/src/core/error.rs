use serde::Serialize;

use crate::core::result::AppResult;

/// Single error taxonomy of the Rust side (D11).
///
/// Variants carry no paths, no SQL and no user input: messages are safe to
/// show in the UI, while the real cause is written to the log by the layer
/// that failed. Each variant maps to one stable `code` the UI branches on.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{message}")]
    Validation {
        field: &'static str,
        message: &'static str,
    },

    #[error("That username is already taken.")]
    UsernameTaken,

    #[error("Invalid username or password.")]
    InvalidCredentials,

    #[error("That account no longer exists.")]
    AccountNotFound,

    #[error("The password could not be processed.")]
    PasswordHashingFailed,

    #[error("The local database is unavailable.")]
    StorageUnavailable,

    #[error("The game folder could not be prepared.")]
    GameFolderUnavailable,

    #[error("The user account or its saved data could not be deleted.")]
    UserDeletionFailed,

    #[error("The application window could not be created.")]
    WindowUnavailable,

    #[error("A cafe shift is already running.")]
    CafeShiftAlreadyRunning,

    #[error("No cafe shift has been started.")]
    CafeNoShift,

    #[error("This cafe shift has already finished.")]
    CafeShiftFinished,

    #[error("That order is no longer waiting.")]
    CafeOrderNotQueued,

    #[error("Finish the order you are already building first.")]
    CafeOrderInProgress,

    #[error("Pick a waiting order first.")]
    CafeNoActiveOrder,

    #[error("That is not the next component of this order.")]
    CafeWrongComponent,

    #[error("You do not have enough Kyats for this purchase.")]
    WalletInsufficientFunds,

    #[error("That product is not for sale.")]
    MarketUnknownProduct,

    #[error("That skill does not exist.")]
    SkillUnknown,

    #[error("That skill is still being learned.")]
    SkillLearningInProgress,

    #[error("The price of that skill level cannot be calculated.")]
    SkillCostOverflow,

    #[error("That skill level cannot be reached.")]
    SkillLevelOverflow,

    #[error("The current time is unavailable.")]
    SkillClockUnavailable,

    #[error("That fixed plan does not exist.")]
    BankUnknownPlan,

    #[error("The regular saving balance is too low.")]
    BankInsufficientSavings,

    #[error("A loan is already active.")]
    BankLoanAlreadyActive,

    #[error("There is no active loan.")]
    BankNoActiveLoan,

    #[error("That loan is above the limit.")]
    BankLoanLimitExceeded,

    #[error("The current time is unavailable.")]
    BankClockUnavailable,

    #[error("There is no blackjack hand in progress.")]
    ZaNoActiveHand,

    #[error("Finish the blackjack hand in progress first.")]
    ZaHandInProgress,

    #[error("That blackjack move is not available right now.")]
    ZaActionNotAllowed,

    #[error("Place a blackjack bet of at least 1 Ks.")]
    ZaInvalidBet,

    #[error("The blackjack deck is exhausted.")]
    ZaDeckExhausted,
}

impl AppError {
    /// A field-level rule violation raised by a domain value object.
    pub const fn validation(field: &'static str, message: &'static str) -> Self {
        Self::Validation { field, message }
    }

    /// Stable identifier the UI branches on. Never a sentence.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Validation { .. } => "auth.validation_failed",
            Self::UsernameTaken => "auth.username_taken",
            Self::InvalidCredentials => "auth.invalid_credentials",
            Self::AccountNotFound => "auth.account_not_found",
            Self::PasswordHashingFailed => "auth.password_hashing_failed",
            Self::StorageUnavailable => "core.storage_unavailable",
            Self::GameFolderUnavailable => "auth.game_folder_unavailable",
            Self::UserDeletionFailed => "auth.user_deletion_failed",
            Self::WindowUnavailable => "core.window_unavailable",
            Self::CafeShiftAlreadyRunning => "cafe.shift_already_running",
            Self::CafeNoShift => "cafe.no_shift",
            Self::CafeShiftFinished => "cafe.shift_finished",
            Self::CafeOrderNotQueued => "cafe.order_not_queued",
            Self::CafeOrderInProgress => "cafe.order_in_progress",
            Self::CafeNoActiveOrder => "cafe.no_active_order",
            Self::CafeWrongComponent => "cafe.wrong_component",
            Self::WalletInsufficientFunds => "wallet.insufficient_funds",
            Self::MarketUnknownProduct => "market.unknown_product",
            Self::SkillUnknown => "skills.unknown_skill",
            Self::SkillLearningInProgress => "skills.learning_in_progress",
            Self::SkillCostOverflow => "skills.cost_unavailable",
            Self::SkillLevelOverflow => "skills.level_unavailable",
            Self::SkillClockUnavailable => "skills.clock_unavailable",
            Self::BankUnknownPlan => "bank.unknown_plan",
            Self::BankInsufficientSavings => "bank.insufficient_savings",
            Self::BankLoanAlreadyActive => "bank.loan_already_active",
            Self::BankNoActiveLoan => "bank.no_active_loan",
            Self::BankLoanLimitExceeded => "bank.loan_limit_exceeded",
            Self::BankClockUnavailable => "bank.clock_unavailable",
            Self::ZaNoActiveHand => "za.no_active_hand",
            Self::ZaHandInProgress => "za.hand_in_progress",
            Self::ZaActionNotAllowed => "za.action_not_allowed",
            Self::ZaInvalidBet => "za.invalid_bet",
            Self::ZaDeckExhausted => "za.deck_exhausted",
        }
    }
}

/// Error body of the IPC envelope. Mirrored in `src/types/ipc.ts`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorDto {
    pub code: String,
    pub message: String,
    pub detail: Option<String>,
}

impl From<&AppError> for ErrorDto {
    fn from(error: &AppError) -> Self {
        let detail = match error {
            AppError::Validation { field, .. } => Some((*field).to_owned()),
            _ => None,
        };

        Self {
            code: error.code().to_owned(),
            message: error.to_string(),
            detail,
        }
    }
}

/// Success body of the IPC envelope.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuccessBody<T> {
    pub ok: bool,
    pub data: T,
}

/// Failure body of the IPC envelope.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailureBody {
    pub ok: bool,
    pub error: ErrorDto,
}

/// The envelope every command returns (D11, ADR 0003):
/// `{ ok: true, data }` or `{ ok: false, error }`.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum CommandResponse<T> {
    Success(SuccessBody<T>),
    Failure(FailureBody),
}

impl<T> CommandResponse<T> {
    pub fn from_result(result: AppResult<T>) -> Self {
        match result {
            Ok(data) => Self::Success(SuccessBody { ok: true, data }),
            Err(error) => Self::Failure(FailureBody {
                ok: false,
                error: ErrorDto::from(&error),
            }),
        }
    }
}

/// Return type of every command.
///
/// Tauri requires an `async` command that takes a borrowed argument (such as
/// `State<'_, T>`) to answer with a `Result`. The envelope already models the
/// failure case, so a command always answers `Ok`; the `Err` variant exists
/// only to satisfy that bound and would be an IPC transport failure produced
/// by Tauri itself, never by a feature.
pub type CommandOutcome<T> = Result<CommandResponse<T>, tauri::ipc::InvokeError>;
