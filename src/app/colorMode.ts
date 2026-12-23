import { useEffect } from 'react'

import { usePref } from '../shared/usePref'

export const MODES = ['auto', 'light', 'dark'] as const

/** The chosen theme, set on <html> where the style sheet reads it. */
export function useColorMode() {
  const [mode, setMode] = usePref('terabye-theme', MODES, 'auto')
  useEffect(() => {
    document.documentElement.dataset.colorMode = mode
  }, [mode])
  return [mode, setMode] as const
}
