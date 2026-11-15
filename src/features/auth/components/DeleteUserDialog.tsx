import { useEffect, useRef } from 'react'
import { Trash2 } from 'lucide-react'

import { Button } from '@/components/ui/Button'
import type { SignedInUser } from '@/types/session'

type DeleteUserDialogProps = {
  readonly user: SignedInUser
  readonly isDeleting: boolean
  readonly onCancel: () => void
  readonly onConfirm: () => Promise<void>
}

export function DeleteUserDialog({
  user,
  isDeleting,
  onCancel,
  onConfirm,
}: DeleteUserDialogProps) {
  const dialogRef = useRef<HTMLDialogElement>(null)

  useEffect(() => {
    const dialog = dialogRef.current
    dialog?.showModal()

    return () => {
      if (dialog?.open) {
        dialog.close()
      }
    }
  }, [])

  return (
    <dialog
      ref={dialogRef}
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="delete-user-title"
      aria-describedby="delete-user-description"
      aria-busy={isDeleting}
      className="m-auto w-[calc(100%-2rem)] max-w-sm rounded-lg border border-border bg-background p-6 text-foreground shadow-lg backdrop:bg-foreground/30"
      onCancel={(event) => {
        event.preventDefault()

        if (!isDeleting) {
          onCancel()
        }
      }}
    >
      <h2 id="delete-user-title" className="text-lg font-semibold">
        Delete {user.username}?
      </h2>
      <p id="delete-user-description" className="mt-2 text-sm text-muted-foreground">
        This permanently deletes the account and its saved game data.
      </p>
      <div className="mt-6 flex justify-end gap-2">
        <Button type="button" variant="outline" disabled={isDeleting} onClick={onCancel} autoFocus>
          Cancel
        </Button>
        <Button
          type="button"
          variant="destructive"
          disabled={isDeleting}
          onClick={() => void onConfirm()}
        >
          <Trash2 aria-hidden="true" />
          Delete
        </Button>
      </div>
    </dialog>
  )
}
