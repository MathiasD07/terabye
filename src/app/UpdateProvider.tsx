import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { ReactNode } from 'react'

import { useCore } from '../core/core'
import type { Newer } from '../core/core'
import { usePref } from '../shared/usePref'
import { UpdateContext } from './update'

const DAY = 24 * 3600_000

/** Looks for a new version when the app opens, then at most once a day when the window comes back. */
export function UpdateProvider({ children }: { children: ReactNode }) {
  const core = useCore()
  const [version, setVersion] = useState('')
  const [newer, setNewer] = useState<Newer | null>(null)
  const [choice, choose] = usePref('terabye-updates', ['on', 'off'], 'on')
  const [installing, setInstalling] = useState(false)
  const [failed, setFailed] = useState<string | null>(null)
  const last = useRef(0)
  const looks = choice === 'on'

  useEffect(() => {
    void core.version().then(setVersion)
  }, [core])

  useEffect(() => {
    if (!looks) return
    const look = async () => {
      if (Date.now() - last.current < DAY) return
      last.current = Date.now()
      // Without a connection, it waits for the next time.
      setNewer(await core.findUpdate().catch(() => null))
    }
    const back = () => void look()
    back()
    window.addEventListener('focus', back)
    return () => window.removeEventListener('focus', back)
  }, [core, looks])

  const setLooks = useCallback(
    (on: boolean) => {
      choose(on ? 'on' : 'off')
      last.current = 0
      if (!on) setNewer(null)
    },
    [choose],
  )

  const install = useCallback(() => {
    setInstalling(true)
    setFailed(null)
    core
      .installUpdate()
      .catch((error: unknown) => setFailed(error instanceof Error ? error.message : String(error)))
      .finally(() => setInstalling(false))
  }, [core])

  const state = useMemo(() => ({ version, newer, looks, setLooks, installing, failed, install }), [version, newer, looks, setLooks, installing, failed, install])
  return <UpdateContext value={state}>{children}</UpdateContext>
}
