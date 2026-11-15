import { invoke } from '@tauri-apps/api/core'

import type { CommandResponse, ErrorDto } from '@/types/ipc'

/**
 * Thrown by `invokeCommand` when the core answers `{ ok: false }`.
 * The UI branches on `code`, never on `message`.
 */
export class IpcError extends Error {
  readonly code: string
  readonly detail: string | null

  constructor(error: ErrorDto) {
    super(error.message)
    this.name = 'IpcError'
    this.code = error.code
    this.detail = error.detail
  }
}

/**
 * Calls a command and unwraps its envelope.
 *
 * Tauri resolves rather than rejects when the core answers with an application
 * error, so the failure branch is translated into a throw exactly once, here.
 * Feature `api/` modules are the only callers.
 */
export async function invokeCommand<TData>(
  command: string,
  args?: Record<string, unknown>,
): Promise<TData> {
  const response = await invoke<CommandResponse<TData>>(command, args)

  if (!response.ok) {
    throw new IpcError(response.error)
  }

  return response.data
}
