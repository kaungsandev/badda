/**
 * Timezone choices for a new account (ADR 0025).
 *
 * The zone is an IANA name such as `Asia/Yangon`. The browser can enumerate the
 * zones it knows; when it cannot, a small fallback list keeps the form usable.
 * The Rust core validates the submitted name again before storing it.
 */
type IntlWithSupportedValues = typeof Intl & {
  supportedValuesOf?: (key: 'timeZone') => string[]
}

/** Used only when the runtime cannot enumerate its zones. */
const FALLBACK_TIMEZONES = [
  'UTC',
  'Africa/Cairo',
  'Africa/Johannesburg',
  'America/Chicago',
  'America/New_York',
  'America/Los_Angeles',
  'America/Sao_Paulo',
  'Asia/Bangkok',
  'Asia/Dubai',
  'Asia/Kolkata',
  'Asia/Shanghai',
  'Asia/Singapore',
  'Asia/Tokyo',
  'Asia/Yangon',
  'Australia/Sydney',
  'Europe/Berlin',
  'Europe/London',
  'Europe/Paris',
  'Pacific/Auckland',
]

/** The zone the machine reports, used as the initial choice. */
export function detectTimezone(): string {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC'
  } catch {
    return 'UTC'
  }
}

/** Every zone the runtime knows, sorted, with the detected zone included. */
export function timezoneOptions(): string[] {
  const intl = Intl as IntlWithSupportedValues
  let zones: string[] = []

  try {
    zones = intl.supportedValuesOf?.('timeZone') ?? []
  } catch {
    zones = []
  }

  if (zones.length === 0) {
    zones = [...FALLBACK_TIMEZONES]
  }

  const detected = detectTimezone()

  if (!zones.includes(detected)) {
    zones = [detected, ...zones]
  }

  return [...new Set(zones)].sort((left, right) => left.localeCompare(right))
}
