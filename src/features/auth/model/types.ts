/** Values the player types on the start page. */
export type Credentials = {
  username: string
  password: string
  /** IANA zone stored with a new account (ADR 0025); ignored on sign-in. */
  timezone: string
}

export type CredentialField = keyof Credentials

/** One nullable message per field; `null` means "no error to show". */
export type CredentialErrors = Record<CredentialField, string | null>

export type CredentialValidation = {
  errors: CredentialErrors
  isValid: boolean
}
