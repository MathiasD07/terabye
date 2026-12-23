import { useEffect, useMemo } from 'react'
import type { ReactNode } from 'react'

import { usePref } from '../shared/usePref'
import { I18nContext, LANGUAGES } from './context'
import { en } from './en'
import { formatAgo, formatBytes } from './format'
import type { Lang } from './format'
import { fr } from './fr'

export function I18nProvider({ children }: { children: ReactNode }) {
  const [choice, choose] = usePref('terabye-language', LANGUAGES, 'auto')
  const mac: Lang = navigator.language.startsWith('fr') ? 'fr' : 'en'
  const lang: Lang = choice === 'auto' ? mac : choice
  const value = useMemo(() => {
    const t = lang === 'fr' ? fr : en
    return { t, lang, size: (bytes: number) => formatBytes(bytes, lang, t.units), ago: (days: number) => formatAgo(days, lang), choice, choose }
  }, [lang, choice, choose])
  useEffect(() => {
    document.documentElement.lang = lang
  }, [lang])
  return <I18nContext value={value}>{children}</I18nContext>
}
