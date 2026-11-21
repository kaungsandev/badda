import { invokeCommand } from '@/lib/ipc'

import type { ListItemsRequestDto, OwnedItemsDto } from './types'

/** Command ids of the `inventory` feature. */
export const INVENTORY_COMMANDS = {
  listItems: 'inventory.list_items',
} as const

/** Lists the owned copies for one account. */
export async function listItems(userId: string): Promise<OwnedItemsDto> {
  const request: ListItemsRequestDto = { userId }

  return invokeCommand<OwnedItemsDto>(INVENTORY_COMMANDS.listItems, { request })
}
