/**
 * Error body of the IPC envelope.
 * Mirrors `ErrorDto` in `src-tauri/src/core/error.rs` field-for-field.
 */
export type ErrorDto = {
  code: string
  message: string
  detail: string | null
}

/**
 * The envelope every Rust command returns.
 * Mirrors `CommandResponse<T>` in `src-tauri/src/core/error.rs`.
 */
export type CommandResponse<TData> =
  | { ok: true; data: TData }
  | { ok: false; error: ErrorDto }
