import { useEffect, useState } from 'react'

import { useCore } from '../core/core'

/** Full Disk Access, read again each time the window comes back; `asked` once System Settings was opened. */
export function useAccess() {
  const core = useCore()
  const [given, setGiven] = useState(false)
  const [asked, setAsked] = useState(false)
  useEffect(() => {
    const read = () => void core.readsAll().then(setGiven)
    read()
    window.addEventListener('focus', read)
    return () => window.removeEventListener('focus', read)
  }, [core])
  const ask = () => {
    setAsked(true)
    void core.openAccess()
  }
  return { given, asked, ask }
}
