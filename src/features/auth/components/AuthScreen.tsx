import { useMemo, useRef, useState } from 'react'
import { ChevronRight, Eye, EyeOff, LogIn, Trash2 } from 'lucide-react'

import { Avatar } from '@/components/ui/Avatar'
import { Button } from '@/components/ui/Button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/Card'
import { Input } from '@/components/ui/Input'
import { Label } from '@/components/ui/Label'
import { cn } from '@/lib/utils'
import type { ScreenProps } from '@/types/navigation'
import type { SignedInUser } from '@/types/session'

import './AuthScreen.css'

import { DeleteUserDialog } from './DeleteUserDialog'
import { useStartAuthentication } from '../hooks/useStartAuthentication'
import { timezoneOptions } from '../model/timezone'
import { MIN_PASSWORD_LENGTH } from '../model/validation'

/**
 * Start page. Presentation only: it renders the accounts that already exist,
 * the two credential fields and the failure the hook reported. Every rule and
 * every command lives in the hook and the gateway.
 *
 * Picking an account fills the username and moves the caret to the password
 * field; the hook then signs that account in instead of registering a new one.
 */
export function AuthScreen({ onAuthenticated }: ScreenProps) {
  const passwordInput = useRef<HTMLInputElement>(null)
  const [isPasswordVisible, setIsPasswordVisible] = useState(false)
  const [userToDelete, setUserToDelete] = useState<SignedInUser | null>(null)
  const {
    users,
    credentials,
    visibleErrors,
    canSubmit,
    isSubmitting,
    deletingUserId,
    selectedUserId,
    failure,
    selectUser,
    deleteAccount,
    setField,
    markTouched,
    submit,
  } = useStartAuthentication({ onAuthenticated })

  const zones = useMemo(() => timezoneOptions(), [])
  const isCreatingAccount = selectedUserId === null

  return (
    <main className="flex min-h-screen items-center justify-center bg-background px-6 py-12 text-foreground">
      <Card className="w-full max-w-sm">
        <CardHeader>
          <CardTitle className="text-lg">Start</CardTitle>
          <CardDescription>Enter your username and password to open badda.</CardDescription>
        </CardHeader>
        <CardContent className="grid gap-5">
          {users.length > 0 ? (
            <ul aria-label="Existing users" className="grid gap-1">
              {users.map((user) => {
                const isSelected = selectedUserId === user.id

                return (
                  <li key={user.id}>
                    <div className="flex items-center gap-1">
                      <Button
                        type="button"
                        variant="ghost"
                        className={cn(
                          'h-auto min-w-0 flex-1 justify-start gap-3 px-2.5 py-2 shadow-xs transition-shadow hover:shadow-sm',
                          isSelected && 'bg-accent text-accent-foreground',
                        )}
                        aria-pressed={isSelected}
                        onClick={() => {
                          selectUser(user)
                          passwordInput.current?.focus()
                        }}
                      >
                        <Avatar name={user.username} />
                        <span className="min-w-0 flex-1 truncate text-left">{user.username}</span>
                        <ChevronRight aria-hidden="true" className="text-muted-foreground" />
                      </Button>
                      <Button
                        type="button"
                        variant="ghost"
                        size="icon"
                        aria-label={`Delete ${user.username}`}
                        disabled={deletingUserId !== null || isSubmitting}
                        onClick={() => {
                          setUserToDelete(user)
                        }}
                      >
                        <Trash2 aria-hidden="true" />
                      </Button>
                    </div>
                  </li>
                )
              })}
            </ul>
          ) : null}

          <form
            className="grid gap-4"
            noValidate
            aria-busy={isSubmitting}
            onSubmit={(event) => {
              event.preventDefault()
              void submit()
            }}
          >
            <div className="grid gap-2">
              <Label htmlFor="username">Username</Label>
              <Input
                id="username"
                name="username"
                autoComplete="username"
                autoCapitalize="none"
                spellCheck={false}
                value={credentials.username}
                onChange={(event) => setField('username', event.target.value)}
                onBlur={() => markTouched('username')}
                aria-invalid={visibleErrors.username ? true : undefined}
                aria-describedby={visibleErrors.username ? 'username-error' : undefined}
              />
              {visibleErrors.username ? (
                <p id="username-error" className="text-sm text-destructive">
                  {visibleErrors.username}
                </p>
              ) : null}
            </div>

            <div className="grid gap-2">
              <div className="flex items-baseline justify-between gap-2">
                <Label htmlFor="password">Password</Label>
                <span className="text-xs text-muted-foreground">
                  {MIN_PASSWORD_LENGTH} characters minimum
                </span>
              </div>
              <div className="relative">
                <Input
                  ref={passwordInput}
                  id="password"
                  name="password"
                  type={isPasswordVisible ? 'text' : 'password'}
                  autoComplete="current-password"
                  className="password-input pr-10"
                  value={credentials.password}
                  onChange={(event) => setField('password', event.target.value)}
                  onBlur={() => markTouched('password')}
                  aria-invalid={visibleErrors.password ? true : undefined}
                  aria-describedby={visibleErrors.password ? 'password-error' : undefined}
                />
                <Button
                  type="button"
                  variant="ghost"
                  size="icon"
                  className="absolute right-0 top-0"
                  aria-label={isPasswordVisible ? 'Hide password' : 'Show password'}
                  aria-pressed={isPasswordVisible}
                  aria-controls="password"
                  onClick={() => setIsPasswordVisible((visible) => !visible)}
                >
                  {isPasswordVisible ? (
                    <EyeOff aria-hidden="true" />
                  ) : (
                    <Eye aria-hidden="true" />
                  )}
                </Button>
              </div>
              {visibleErrors.password ? (
                <p id="password-error" className="text-sm text-destructive">
                  {visibleErrors.password}
                </p>
              ) : null}
            </div>

            {isCreatingAccount ? (
              <div className="grid gap-2">
                <Label htmlFor="timezone">Timezone</Label>
                <select
                  id="timezone"
                  name="timezone"
                  className={cn(
                    'flex h-9 w-full min-w-0 rounded-md border border-input bg-transparent px-3 py-1 text-base shadow-xs outline-none transition-[color,box-shadow] md:text-sm dark:bg-input/30',
                    'focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50',
                    'aria-invalid:border-destructive aria-invalid:ring-destructive/20',
                  )}
                  value={credentials.timezone}
                  onChange={(event) => setField('timezone', event.target.value)}
                  onBlur={() => markTouched('timezone')}
                  aria-invalid={visibleErrors.timezone ? true : undefined}
                  aria-describedby={visibleErrors.timezone ? 'timezone-error' : 'timezone-hint'}
                >
                  {zones.map((zone) => (
                    <option key={zone} value={zone}>
                      {zone.replace(/_/g, ' ')}
                    </option>
                  ))}
                </select>
                {visibleErrors.timezone ? (
                  <p id="timezone-error" className="text-sm text-destructive">
                    {visibleErrors.timezone}
                  </p>
                ) : (
                  <p id="timezone-hint" className="text-xs text-muted-foreground">
                    Stored with the account. Daily interest is credited at your local midnight.
                  </p>
                )}
              </div>
            ) : null}

            {failure ? (
              <p role="alert" className="text-sm text-destructive">
                {failure}
              </p>
            ) : null}

            <Button type="submit" className="w-full" disabled={!canSubmit}>
              <LogIn aria-hidden="true" />
              Continue
            </Button>
          </form>
        </CardContent>
      </Card>
      {userToDelete ? (
        <DeleteUserDialog
          user={userToDelete}
          isDeleting={deletingUserId === userToDelete.id}
          onCancel={() => {
            setUserToDelete(null)
          }}
          onConfirm={async () => {
            if (await deleteAccount(userToDelete)) {
              setUserToDelete(null)
            }
          }}
        />
      ) : null}
    </main>
  )
}
