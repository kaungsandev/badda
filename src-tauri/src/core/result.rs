use crate::core::error::AppError;

/// Every fallible function of the Rust side returns this alias. Errors are
/// values, mapped to the IPC envelope in exactly one place (`core::error`).
pub type AppResult<T> = Result<T, AppError>;
