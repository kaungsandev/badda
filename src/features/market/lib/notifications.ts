import { toast } from '@yusufceng1z/ding-react'

type ActionNotificationId = ReturnType<typeof toast.loading>
type ActionNotificationType = 'success' | 'error'

export function startPurchaseNotification(productName: string): ActionNotificationId {
  return toast.loading(`Buying ${productName}`)
}

export function finishPurchaseNotification(
  id: ActionNotificationId,
  type: ActionNotificationType,
  title: string,
): void {
  toast.update(id, { type, title })
}

export function notifyMarketFailure(message: string): void {
  toast.error(message)
}
