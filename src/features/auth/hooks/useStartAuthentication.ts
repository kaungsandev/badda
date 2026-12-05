import { useState } from 'react'

import type { SignedInUser } from '@/types/session'

import { registerUser, signIn } from '../api/client'
import { finishActionNotification, startActionNotification } from '../lib/notifications'
import { describeFailure } from '../model/failure'
import type { Credentials } from '../model/types'
import { useCredentialsForm } from './useCredentialsForm'
import { useUserDirectory } from './useUserDirectory'

type StartAuthenticationOptions = {
  /** Called once the core has verified or created the account. */
  readonly onAuthenticated: (user: SignedInUser) => void
}

/**
 * Application service of the start page.
 *
 * One form serves both intents. The typed username decides which command runs:
 * a username that matches a listed account signs that account in, anything else
 * creates a new one. That keeps a single Continue button while leaving the
 * distinction to the account table the core owns, not to a UI guess.
 */
export function useStartAuthentication({ onAuthenticated }: StartAuthenticationOptions) {
  const directory = useUserDirectory()
  const form = useCredentialsForm()
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [deletingUserId, setDeletingUserId] = useState<string | null>(null)

  const typedUsername = form.credentials.username.trim()
  const selectedUser = directory.users.find((user) => user.username === typedUsername) ?? null
  const isBusy = isSubmitting || directory.isLoading

  /** Fills the form with an existing account and clears the previous secret. */
  function selectUser(user: SignedInUser): void {
    form.setField('username', user.username)
    form.setField('password', '')
  }

  async function deleteAccount(user: SignedInUser): Promise<boolean> {
    if (deletingUserId !== null || isSubmitting) {
      return false
    }

    setDeletingUserId(user.id)
    const notificationId = startActionNotification('Deleting account and saved data…')

    try {
      const deletedUserId = await directory.deleteUser(user.id)

      if (selectedUser?.id === deletedUserId) {
        form.reset()
      }

      finishActionNotification(notificationId, 'success', 'Account and saved data deleted')
      return true
    } catch (error) {
      finishActionNotification(notificationId, 'error', describeFailure(error))
      return false
    } finally {
      setDeletingUserId(null)
    }
  }

  async function submit(): Promise<void> {
    if (!form.canSubmit || isBusy || deletingUserId !== null) {
      return
    }

    setIsSubmitting(true)

    const credentials: Credentials = {
      username: typedUsername,
      password: form.credentials.password,
      timezone: form.credentials.timezone,
    }
    const isSigningIn = selectedUser !== null
    const notificationId = startActionNotification(
      isSigningIn ? 'Signing in…' : 'Creating account…',
    )

    try {
      const user = selectedUser ? await signIn(credentials) : await registerUser(credentials)
      finishActionNotification(
        notificationId,
        'success',
        isSigningIn ? 'Signed in' : 'Account created',
      )
      onAuthenticated(user)
    } catch (error) {
      finishActionNotification(notificationId, 'error', describeFailure(error))
    } finally {
      setIsSubmitting(false)
    }
  }

  return {
    users: directory.users,
    credentials: form.credentials,
    visibleErrors: form.visibleErrors,
    canSubmit: form.canSubmit && !isBusy && deletingUserId === null,
    isSubmitting,
    deletingUserId,
    selectedUserId: selectedUser?.id ?? null,
    failure: directory.error,
    selectUser,
    deleteAccount,
    setField: form.setField,
    markTouched: form.markTouched,
    submit,
  }
}
