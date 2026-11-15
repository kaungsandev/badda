import { useMemo, useState } from 'react'

import type { CredentialErrors, CredentialField, Credentials } from '../model/types'
import { validateCredentials } from '../model/validation'

type TouchedFields = Record<CredentialField, boolean>

const INITIAL_CREDENTIALS: Credentials = { username: '', password: '' }

const INITIAL_TOUCHED: TouchedFields = { username: false, password: false }

/**
 * Form orchestration for the start page: holds what was typed, derives the
 * validation result, and only surfaces an error for a field the player has
 * already left.
 */
export function useCredentialsForm() {
  const [credentials, setCredentials] = useState<Credentials>(INITIAL_CREDENTIALS)
  const [touched, setTouched] = useState<TouchedFields>(INITIAL_TOUCHED)

  const validation = useMemo(() => validateCredentials(credentials), [credentials])

  const visibleErrors: CredentialErrors = {
    username: touched.username ? validation.errors.username : null,
    password: touched.password ? validation.errors.password : null,
  }

  function setField(field: CredentialField, value: string): void {
    setCredentials((current) => ({ ...current, [field]: value }))
  }

  function markTouched(field: CredentialField): void {
    setTouched((current) => (current[field] ? current : { ...current, [field]: true }))
  }

  function reset(): void {
    setCredentials(INITIAL_CREDENTIALS)
    setTouched(INITIAL_TOUCHED)
  }

  return {
    credentials,
    visibleErrors,
    canSubmit: validation.isValid,
    setField,
    markTouched,
    reset,
  }
}
