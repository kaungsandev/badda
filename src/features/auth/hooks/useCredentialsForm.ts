import { useMemo, useState } from 'react'

import type { CredentialErrors, CredentialField, Credentials } from '../model/types'
import { detectTimezone } from '../model/timezone'
import { validateCredentials } from '../model/validation'

type TouchedFields = Record<CredentialField, boolean>

function initialCredentials(): Credentials {
  return { username: '', password: '', timezone: detectTimezone() }
}

function initialTouched(): TouchedFields {
  return { username: false, password: false, timezone: false }
}

/**
 * Form orchestration for the start page: holds what was typed, derives the
 * validation result, and only surfaces an error for a field the player has
 * already left.
 */
export function useCredentialsForm() {
  const [credentials, setCredentials] = useState<Credentials>(initialCredentials)
  const [touched, setTouched] = useState<TouchedFields>(initialTouched)

  const validation = useMemo(() => validateCredentials(credentials), [credentials])

  const visibleErrors: CredentialErrors = {
    username: touched.username ? validation.errors.username : null,
    password: touched.password ? validation.errors.password : null,
    timezone: touched.timezone ? validation.errors.timezone : null,
  }

  function setField(field: CredentialField, value: string): void {
    setCredentials((current) => ({ ...current, [field]: value }))
  }

  function markTouched(field: CredentialField): void {
    setTouched((current) => (current[field] ? current : { ...current, [field]: true }))
  }

  function reset(): void {
    setCredentials(initialCredentials())
    setTouched(initialTouched())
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
