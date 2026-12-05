/**
 * Request of `auth.sign_in`.
 * Mirrors `CredentialsDto` in
 * `src-tauri/src/features/auth/dto/credentials_dto.rs` field-for-field.
 */
export type CredentialsDto = {
  username: string
  password: string
}

/**
 * Request of `auth.register_user`.
 * Mirrors `RegisterRequestDto` in
 * `src-tauri/src/features/auth/dto/register_request_dto.rs` field-for-field.
 * The timezone is an IANA zone name chosen at account creation (ADR 0025).
 */
export type RegisterRequestDto = {
  username: string
  password: string
  timezone: string
}

/**
 * Response of `auth.register_user`, `auth.sign_in` and `auth.list_users`.
 * Mirrors `UserDto` in `src-tauri/src/features/auth/dto/user_dto.rs`
 * field-for-field. Contains no filesystem path.
 */
export type UserDto = {
  id: string
  username: string
  timezone: string
}

/**
 * Request of `auth.delete_user`.
 * Mirrors `DeleteUserRequestDto` in
 * `src-tauri/src/features/auth/dto/delete_user_dto.rs`.
 */
export type DeleteUserRequestDto = {
  userId: string
}

/**
 * Response of `auth.delete_user`.
 * Mirrors `DeletedUserDto` in
 * `src-tauri/src/features/auth/dto/delete_user_dto.rs`.
 */
export type DeletedUserDto = {
  userId: string
}
