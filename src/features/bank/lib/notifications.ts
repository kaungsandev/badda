import { toast } from '@yusufceng1z/ding-react'

type ActionNotificationId = ReturnType<typeof toast.loading>
type ActionNotificationType = 'success' | 'error'

export function startBankNotification(title: string): ActionNotificationId {
  return toast.loading(title)
}

export function finishBankNotification(
  id: ActionNotificationId,
  type: ActionNotificationType,
  title: string,
): void {
  toast.update(id, { type, title })
}
