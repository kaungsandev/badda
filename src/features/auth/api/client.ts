import { invokeCommand } from '@/lib/ipc'
import type { SignedInUser } from '@/types/session'

import type { Credentials } from '../model/types'
import type {
  CredentialsDto,
  DeleteUserRequestDto,
  DeletedUserDto,
  RegisterRequestDto,
  UserDto,
} from './types'

/**
 * Command ids of the `auth` feature. `<feature>.<verb>_<noun>` (§6).
 * The payload is always the single `request` object the Rust command takes.
 */
export const AUTH_COMMANDS = {
  listUsers: 'auth.list_users',
  deleteUser: 'auth.delete_user',
  registerUser: 'auth.register_user',
  signIn: 'auth.sign_in',
} as const

/** Boundary mapping: the DTO shape is the wire contract, not the UI model. */
function toSignedInUser(dto: UserDto): SignedInUser {
  return { id: dto.id, username: dto.username, timezone: dto.timezone }
}

function toCredentialsDto(credentials: Credentials): CredentialsDto {
  return { username: credentials.username, password: credentials.password }
}

function toRegisterRequestDto(credentials: Credentials): RegisterRequestDto {
  return {
    username: credentials.username,
    password: credentials.password,
    timezone: credentials.timezone,
  }
}

/**
 * Every account stored on this machine, ordered by username.
 * Contains no password material and no filesystem path.
 */
export async function listUsers(): Promise<SignedInUser[]> {
  const users = await invokeCommand<UserDto[]>(AUTH_COMMANDS.listUsers)

  return users.map(toSignedInUser)
}

/** Permanently removes the account and its game folder. */
export async function deleteUser(userId: string): Promise<string> {
  const request: DeleteUserRequestDto = { userId }
  const deletedUser = await invokeCommand<DeletedUserDto>(AUTH_COMMANDS.deleteUser, {
    request,
  })

  return deletedUser.userId
}

/**
 * Creates an account: row in SQLite, Argon2id hash, timezone, game folder.
 * Rejects with `IpcError`; `auth.username_taken` means the name is in use.
 */
export async function registerUser(credentials: Credentials): Promise<SignedInUser> {
  const user = await invokeCommand<UserDto>(AUTH_COMMANDS.registerUser, {
    request: toRegisterRequestDto(credentials),
  })

  return toSignedInUser(user)
}

/**
 * Verifies an existing account.
 * Rejects with `IpcError`; `auth.invalid_credentials` covers an unknown
 * username and a wrong password alike.
 */
export async function signIn(credentials: Credentials): Promise<SignedInUser> {
  const user = await invokeCommand<UserDto>(AUTH_COMMANDS.signIn, {
    request: toCredentialsDto(credentials),
  })

  return toSignedInUser(user)
}
