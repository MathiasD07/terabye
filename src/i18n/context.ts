import { createContext, use } from 'react'

import type { Lang } from './format'
import type { Texts } from './fr'

export const LANGUAGES = ['auto', 'fr', 'en'] as const
export type LanguageChoice = (typeof LANGUAGES)[number]

type I18n = { t: Texts; lang: Lang; size: (bytes: number) => string; ago: (days: number) => string; choice: LanguageChoice; choose: (choice: LanguageChoice) => void }

export const I18nContext = createContext<I18n | null>(null)

export function useI18n() {
  const value = use(I18nContext)
  if (!value) throw new Error('I18nProvider manquant')
  return value
}
