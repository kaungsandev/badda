import { clsx, type ClassValue } from 'clsx'
import { twMerge } from 'tailwind-merge'

/**
 * Merge class names, letting later Tailwind utilities win over earlier ones.
 * Shared kernel: no feature knowledge, no runtime state.
 */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs))
}
