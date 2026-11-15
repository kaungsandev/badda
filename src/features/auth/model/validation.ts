import type { CredentialErrors, CredentialValidation, Credentials } from './types'

/** A password is accepted from this length upwards. */
export const MIN_PASSWORD_LENGTH = 8

export const USERNAME_REQUIRED_MESSAGE = 'Enter your username.'

export const PASSWORD_TOO_SHORT_MESSAGE = `Use at least ${MIN_PASSWORD_LENGTH} characters.`

/**
 * Pure rule set for the start page. No React, no transport, no side effects.
 */
export function validateCredentials(credentials: Credentials): CredentialValidation {
  const errors: CredentialErrors = {
    username: credentials.username.trim().length === 0 ? USERNAME_REQUIRED_MESSAGE : null,
    password: credentials.password.length < MIN_PASSWORD_LENGTH ? PASSWORD_TOO_SHORT_MESSAGE : null,
  }

  return {
    errors,
    isValid: errors.username === null && errors.password === null,
  }
}
