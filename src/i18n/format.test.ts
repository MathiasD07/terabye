import { expect, it } from 'vitest'

import { formatAgo, formatBytes } from './format'
import { fr } from './fr'

it('writes a size in the language, with one decimal from GB up', () => {
  expect(formatBytes(21_430_000_000, 'fr', fr.units)).toBe('21,4\u00A0Go')
  expect(formatBytes(850_400_000, 'fr', fr.units)).toBe('850\u00A0Mo')
  expect(formatBytes(173_000_000_000, 'en', ['B', 'KB', 'MB', 'GB', 'TB'])).toBe('173\u00A0GB')
})

it('moves to the next unit rather than writing 1000', () => {
  expect(formatBytes(999_800_000, 'fr', fr.units)).toBe('1,0\u00A0Go')
})

it('tells a past date with the largest unit', () => {
  expect(formatAgo(0, 'fr')).toBe('aujourd’hui')
  expect(formatAgo(12, 'en')).toBe('12 days ago')
  expect(formatAgo(95, 'en')).toBe('3 months ago')
})
