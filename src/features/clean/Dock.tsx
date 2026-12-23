import { AnimatePresence, motion } from 'motion/react'

import { useSession } from '../../app/session'
import { useI18n } from '../../i18n/context'
import { total } from '../../model/find'
import { QUICK } from '../../shared/motion'
import { Button } from '../../shared/ui/button'

/** What is selected, from one screen to the next, and what comes next. */
export function Dock() {
  const { t, size } = useI18n()
  const { items, selected, clear, open } = useSession()
  const chosen = items.filter(item => selected.has(item.id))
  return (
    <AnimatePresence>
      {chosen.length ? (
        <motion.div
          initial={{ opacity: 0, y: 16 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 16 }}
          transition={QUICK}
          className="pointer-events-none absolute inset-x-0 bottom-5 z-30 flex justify-center @4xl/page:group-has-[aside]/main:right-[calc(min(var(--side),100%-24rem)+0.5rem)]"
        >
          <div className="pointer-events-auto flex items-center gap-1.5 rounded-2xl bg-card py-2 pr-2 pl-4 shadow-float">
            <span className="font-semibold tabular-nums">{size(total(chosen))}</span>
            <span className="mr-2 text-soft tabular-nums">{t.explore.selected(chosen.length)}</span>
            <Button variant="ghost" onClick={clear}>
              {t.explore.clear}
            </Button>
            <Button onClick={() => open(chosen)}>{t.explore.review}</Button>
          </div>
        </motion.div>
      ) : null}
    </AnimatePresence>
  )
}
