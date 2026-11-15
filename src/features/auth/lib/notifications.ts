import { toast } from '@yusufceng1z/ding-react'

type ActionNotificationId = ReturnType<typeof toast.loading>
type ActionNotificationType = 'success' | 'error'

export function startActionNotification(title: string): ActionNotificationId {
  return toast.loading(title)
}

export function finishActionNotification(
  id: ActionNotificationId,
  type: ActionNotificationType,
  title: string,
): void {
  toast.update(id, { type, title })
}
