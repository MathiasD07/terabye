import { motion } from 'motion/react'
import { useCallback, useEffect } from 'react'

import { useSession } from '../../app/session'
import { useAccess } from '../../app/useAccess'
import { useCore } from '../../core/core'
import { useI18n } from '../../i18n/context'
import { Button } from '../../shared/ui/button'

/** "terabyte" loses its t and becomes "terabye": the name does what the app does. */
const Name = () => (
  <span aria-label="Terabye" role="img" className="flex text-7xl font-semibold tracking-tighter">
    <span>teraby</span>
    <motion.span initial={{ width: 'auto' }} animate={{ width: 0 }} transition={{ delay: 1.35, duration: 0.45, ease: [0.3, 0, 0.1, 1] }} className="flex">
      <motion.span initial={{ y: 0, rotate: 0, opacity: 1 }} animate={{ y: 90, rotate: 24, opacity: 0 }} transition={{ delay: 0.9, duration: 0.6, ease: [0.5, 0, 0.9, 0.5] }} className="text-freed">
        t
      </motion.span>
    </motion.span>
    <span>e</span>
  </span>
)

export function WelcomePage() {
  const { t } = useI18n()
  const { scan } = useSession()
  const { given, asked, ask } = useAccess()
  const core = useCore()
  const start = useCallback(() => {
    localStorage.setItem('terabye-seen', 'yes')
    scan()
  }, [scan])
  useEffect(() => {
    if (given) start()
  }, [given, start])
  return (
    <div className="flex h-dvh flex-col">
      <div data-tauri-drag-region className="h-(--bar) shrink-0" />
      <main className="flex flex-1 flex-col items-center justify-center gap-10 px-8 pb-20 text-center">
        <Name />
        <div className="grid max-w-md gap-2">
          <h1 className="text-xl font-semibold tracking-tight text-balance">{asked ? t.welcome.askedTitle : t.welcome.title}</h1>
          <p className="text-soft text-pretty">{asked ? t.welcome.askedText : t.welcome.text}</p>
        </div>
        <div className="flex gap-2">
          <Button size="lg" onClick={asked ? () => void core.reopen() : ask}>
            {asked ? t.welcome.reopen : t.welcome.allow}
          </Button>
          <Button size="lg" variant="ghost" onClick={start}>
            {t.welcome.skip}
          </Button>
        </div>
      </main>
    </div>
  )
}
