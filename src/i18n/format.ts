export type Lang = 'fr' | 'en'

/** A size the way macOS writes it: units of 1000, one decimal from GB up. */
export function formatBytes(bytes: number, lang: Lang, units: readonly string[]) {
  let value = bytes
  let unit = 0
  while (Math.round(value) >= 1000 && unit < units.length - 1) {
    value /= 1000
    unit += 1
  }
  const digits = unit >= 3 && value < 100 ? 1 : 0
  return `${new Intl.NumberFormat(lang, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value)}\u00A0${units[unit]}`
}

/** "12 days ago", "today": the largest unit that fits. */
export function formatAgo(days: number, lang: Lang) {
  const say = new Intl.RelativeTimeFormat(lang, { numeric: 'auto' })
  if (days < 31) return say.format(-days, 'day')
  return days < 365 ? say.format(-Math.round(days / 30), 'month') : say.format(-Math.round(days / 365), 'year')
}
