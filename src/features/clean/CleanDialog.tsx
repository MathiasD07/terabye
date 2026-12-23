import { Dialog } from '@base-ui/react/dialog'
import { CheckIcon } from 'lucide-react'
import { useState } from 'react'

import { useSession } from '../../app/session'
import { useCore } from '../../core/core'
import type { Step } from '../../core/core'
import { useI18n } from '../../i18n/context'
import { total } from '../../model/find'
import type { Item } from '../../model/types'
import { Button } from '../../shared/ui/button'
import { Review } from './Review'
import { keptOf } from './plan'
import type { Steps } from './plan'

type Work = { going: Item[]; steps: Steps; done: boolean }

/** What stayed, and why. */
function Kept({ items, work }: { items: readonly Item[]; work: Work }) {
  const { t } = useI18n()
  const kept = keptOf(items, work.going, work.steps)
  if (!kept.length) return null
  return (
    <section className="min-h-0 overflow-y-auto">
      <h3 className="mb-1 font-semibold">{t.clean.kept}</h3>
      <ul>
        {kept.map(({ item, reason }) => (
          <li key={item.id} className="flex h-7 items-center gap-3">
            <span className="min-w-0 flex-1 truncate">{item.name}</span>
            <span className="text-soft">{t.clean.reasons[reason]}</span>
          </li>
        ))}
      </ul>
    </section>
  )
}

/** The progress, then the result: the same bar fills up and stays. */
function Progress({ items, work, onClose }: { items: readonly Item[]; work: Work; onClose: () => void }) {
  const { t, size } = useI18n()
  const { disk } = useSession()
  const bytesOf = (list: readonly Item[]) => list.reduce((sum, { id }) => sum + (work.steps.get(id)?.bytes ?? 0), 0)
  const passed = work.going.filter(({ id }) => work.steps.has(id))
  const trash = bytesOf(passed.filter(item => item.removal === 'trash'))
  const freed = bytesOf(passed) - trash
  const share = work.done ? 1 : total(passed) / total(work.going)
  // Everything went to the Trash: nothing is given back yet, and the title says so.
  const onlyTrash = trash > 0 && !freed
  const now = work.going.find(({ id }) => !work.steps.has(id))
  return (
    <div className="flex min-h-0 flex-col gap-6 px-6 pt-8 pb-6">
      <div>
        <Dialog.Title className="flex items-center gap-2.5 text-4xl font-semibold tracking-tighter tabular-nums">
          {work.done && (freed || trash) ? (
            <span className="flex size-8 items-center justify-center rounded-full bg-freed text-on-freed">
              <CheckIcon className="size-5 stroke-3" />
            </span>
          ) : null}
          {onlyTrash ? t.clean.inTrash(size(trash)) : t.clean.done(size(freed))}
        </Dialog.Title>
        <p className="mt-1.5 truncate text-soft">{work.done ? `${size(disk.free)} ${t.clean.freeNow}` : `${t.clean.running} ${now ? now.name : ''}`}</p>
      </div>
      <span
        role="progressbar"
        aria-valuenow={Math.round(share * 100)}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-label={t.clean.running}
        className="flex h-2.5 shrink-0 overflow-hidden rounded-full bg-ink/10"
      >
        <span style={{ width: `${share * 100}%` }} className="rounded-full bg-freed transition-[width] duration-300" />
      </span>
      {work.done ? (
        <>
          <Kept items={items} work={work} />
          <div className="flex items-center justify-between gap-4">
            <span className="text-soft">{trash && freed ? t.clean.inTrash(size(trash)) : null}</span>
            <Button onClick={onClose}>{t.clean.close}</Button>
          </div>
        </>
      ) : null}
    </div>
  )
}

function Content({ items, onBusy }: { items: Item[]; onBusy: (busy: boolean) => void }) {
  const { t } = useI18n()
  const { close, finish, precious } = useSession()
  const core = useCore()
  const [work, setWork] = useState<Work | null>(null)
  const go = async (going: Item[], confirmed: ReadonlySet<string>) => {
    const steps = new Map<string, Step>()
    setWork({ going, steps, done: false })
    onBusy(true)
    const step = (one: Step) => {
      steps.set(one.id, one)
      setWork({ going, steps: new Map(steps), done: false })
    }
    // What got no answer is shown as refused.
    await core.clean(going, { confirmed, definitive: precious === 'delete' }, step).catch(() => null)
    finish(steps)
    setWork({ going, steps, done: true })
    onBusy(false)
  }
  if (work) return <Progress items={items} work={work} onClose={close} />
  return (
    <>
      <Dialog.Title className="px-6 pt-6 pb-4 text-xl font-semibold tracking-tight">{t.clean.title}</Dialog.Title>
      <Review items={items} onCancel={close} onGo={(going, confirmed) => void go(going, confirmed)} />
    </>
  )
}

/** The cleanup dialog: review, delete, see what was gained. */
export function CleanDialog() {
  const { review, close } = useSession()
  // Escape does not hide a cleanup in progress.
  const [busy, setBusy] = useState(false)
  return (
    <Dialog.Root open={review !== null} disablePointerDismissal onOpenChange={() => (busy ? undefined : close())}>
      <Dialog.Portal>
        <Dialog.Backdrop className="fixed inset-0 z-40 bg-black/25 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0 dark:bg-black/55" />
        <Dialog.Popup className="fixed top-1/2 left-1/2 z-50 flex max-h-[min(42rem,calc(100dvh-4rem))] w-[min(32rem,calc(100vw-3rem))] -translate-1/2 flex-col overflow-hidden rounded-2xl bg-card shadow-float transition duration-150 outline-none data-ending-style:scale-97 data-ending-style:opacity-0 data-starting-style:scale-97 data-starting-style:opacity-0">
          {review ? <Content items={review} onBusy={setBusy} /> : null}
        </Dialog.Popup>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
