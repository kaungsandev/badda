/**
 * Request of `auth.register_user` and `auth.sign_in`.
 * Mirrors `CredentialsDto` in
 * `src-tauri/src/features/auth/dto/credentials_dto.rs` field-for-field.
 */
export type CredentialsDto = {
  username: string
  password: string
}

/**
 * Response of `auth.register_user` and `auth.sign_in`.
 * Mirrors `UserDto` in `src-tauri/src/features/auth/dto/user_dto.rs`
 * field-for-field. Contains no filesystem path.
 */
export type UserDto = {
  id: string
  username: string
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
