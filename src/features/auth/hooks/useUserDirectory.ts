import { useEffect, useState } from 'react'

import type { SignedInUser } from '@/types/session'

import { deleteUser as deleteUserCommand, listUsers } from '../api/client'
import { describeFailure } from '../model/failure'

/**
 * Reads the accounts that already exist on this machine.
 *
 * The list is a projection of the account table (ADR 0004): it is fetched when
 * the screen mounts, never cached across screens, and an unreadable list leaves
 * the form usable for a new account.
 */
export function useUserDirectory() {
  const [users, setUsers] = useState<SignedInUser[]>([])
  const [error, setError] = useState<string | null>(null)
  const [isLoading, setIsLoading] = useState(true)

  useEffect(() => {
    let active = true

    async function load(): Promise<void> {
      try {
        const loaded = await listUsers()

        if (active) {
          setUsers(loaded)
          setError(null)
        }
      } catch (failure) {
        if (active) {
          setUsers([])
          setError(describeFailure(failure))
        }
      } finally {
        if (active) {
          setIsLoading(false)
        }
      }
    }

    void load()

    return () => {
      active = false
    }
  }, [])

  async function deleteUser(userId: string): Promise<string> {
    const deletedUserId = await deleteUserCommand(userId)
    setUsers((current) => current.filter((user) => user.id !== deletedUserId))
    return deletedUserId
  }

  return { users, error, isLoading, deleteUser }
}
