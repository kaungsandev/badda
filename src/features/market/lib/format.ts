import type { MarketEffect } from '../model/types'

const wholeKyats = new Intl.NumberFormat('en-US')

export function formatPrice(price: number): string {
  return `Ks ${wholeKyats.format(price)}`
}

export function formatLabel(value: string): string {
  return value.replace(/_/g, ' ').replace(/\b[a-z]/g, (letter) => letter.toUpperCase())
}

export function describeEffect(effect: MarketEffect): string {
  const signedValue = effect.value > 0 ? `+${effect.value}` : String(effect.value)
  const value = effect.operation === 'percent' ? `${signedValue}%` : signedValue
  const details = [
    formatLabel(effect.domain),
    formatLabel(effect.operation),
    `${effect.chancePercent}% chance`,
    `${formatLabel(effect.stacking)} stacking`,
  ]

  if (effect.condition !== null) {
    details.push(`Condition: ${formatLabel(effect.condition)}`)
  }

  return `${formatLabel(effect.target)} ${value} (${details.join(', ')})`
}
