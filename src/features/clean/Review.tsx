import { useState } from 'react'
import type { ReactNode } from 'react'

import { useSession } from '../../app/session'
import { useCore } from '../../core/core'
import { useI18n } from '../../i18n/context'
import { total } from '../../model/find'
import type { Item, Removal } from '../../model/types'
import { Button } from '../../shared/ui/button'
import { Check } from '../../shared/ui/check'
import { useNote } from '../explore/useNote'
import { goes, linesOf, openApps } from './plan'
import type { Answers } from './plan'

const Block = ({ title, note, children }: { title: string; note?: string; children: ReactNode }) => (
  <section>
    <h3 className="mb-1 flex items-baseline justify-between gap-3 font-semibold">
      {title}
      {note ? <span className="text-xs font-normal text-soft">{note}</span> : null}
    </h3>
    <ul className="grid">{children}</ul>
  </section>
)

function OpenApps({ items, quit, onQuit }: { items: readonly Item[]; quit: ReadonlySet<string>; onQuit: (app: string) => void }) {
  const { t, size } = useI18n()
  const core = useCore()
  const { closed } = useSession()
  const [leaving, setLeaving] = useState<string | null>(null)
  const [refused, setRefused] = useState<ReadonlySet<string>>(new Set())
  const apps = openApps(items, quit)
  if (!apps.length) return null
  const leave = async (app: string) => {
    setLeaving(app)
    const gone = await core.quit(app).catch(() => false)
    setLeaving(null)
    if (gone) {
      closed(app)
      onQuit(app)
    } else setRefused(before => new Set([...before, app]))
  }
  return (
    <Block title={t.clean.open}>
      {apps.map(({ app, bytes }) => (
        <li key={app} className="flex h-9 items-center gap-3">
          <span className="min-w-0 flex-1 truncate">
            {app}
            {refused.has(app) && leaving !== app ? <span className="ml-2 text-warn">{t.clean.stillOpen}</span> : null}
          </span>
          <span className="text-soft tabular-nums">{size(bytes)}</span>
          <Button variant="secondary" size="sm" loading={leaving === app} disabled={leaving !== null} onClick={() => void leave(app)}>
            {t.clean.quit}
          </Button>
        </li>
      ))}
    </Block>
  )
}

function Risky({ items, confirmed, onConfirm }: { items: readonly Item[]; confirmed: ReadonlySet<string>; onConfirm: (id: string, on: boolean) => void }) {
  const { t, size } = useI18n()
  const say = useNote()
  if (!items.length) return null
  return (
    <Block title={t.clean.risky}>
      {items.map(item => (
        <li key={item.id}>
          <label className="flex gap-3 py-2">
            <Check label={item.name} checked={confirmed.has(item.id)} onChange={on => onConfirm(item.id, on)} className="mt-0.5" />
            <span className="min-w-0 flex-1">
              <span className="flex flex-wrap gap-x-2">
                <span className="font-medium">{item.name}</span>
                <span className="text-warn">{item.notes.map(say).join(', ')}</span>
              </span>
              <span className="block text-xs text-soft">{t.kinds[item.kind].after}</span>
            </span>
            <span className="text-soft tabular-nums">{size(item.bytes)}</span>
          </label>
        </li>
      ))}
    </Block>
  )
}

const ORDER: Removal[] = ['delete', 'trash', 'admin']

/** What will go and how, before doing it. */
export function Review({ items, onCancel, onGo }: { items: readonly Item[]; onCancel: () => void; onGo: (items: Item[], confirmed: ReadonlySet<string>) => void }) {
  const { t, size } = useI18n()
  const [answers, setAnswers] = useState<Answers>({ quit: new Set(), confirmed: new Set() })
  const going = items.filter(item => goes(item, answers))
  const titles = { delete: [t.clean.now, undefined], trash: [t.clean.trash, t.clean.trashAfter], admin: [t.clean.admin, t.clean.adminAfter] } as const
  const confirm = (id: string, on: boolean) =>
    setAnswers(before => {
      const confirmed = new Set(before.confirmed)
      if (on) confirmed.add(id)
      else confirmed.delete(id)
      return { ...before, confirmed }
    })
  return (
    <>
      <div className="grid min-h-0 flex-1 auto-rows-max gap-6 overflow-y-auto px-6 pt-1 pb-5">
        <Risky items={items.filter(item => item.level === 'careful')} confirmed={answers.confirmed} onConfirm={confirm} />
        <OpenApps items={items} quit={answers.quit} onQuit={app => setAnswers(before => ({ ...before, quit: new Set([...before.quit, app]) }))} />
        {ORDER.map(removal => {
          const list = going.filter(item => item.removal === removal)
          const [title, note] = titles[removal]
          return list.length ? (
            <Block key={removal} title={title} note={note}>
              {linesOf(list).map(line => (
                <li key={line.kind} className="flex h-7 items-center gap-3">
                  <span className="flex-1 truncate">{t.kinds[line.kind].name}</span>
                  <span className="text-xs text-soft">{t.items(line.count)}</span>
                  <span className="w-16 text-right tabular-nums">{size(line.bytes)}</span>
                </li>
              ))}
            </Block>
          ) : null
        })}
      </div>
      <footer className="flex items-center justify-end gap-2 border-t border-line px-6 py-4">
        <Button variant="secondary" onClick={onCancel}>
          {t.clean.cancel}
        </Button>
        <Button variant="danger" disabled={!going.length} onClick={() => onGo(going, answers.confirmed)}>
          {t.clean.go(size(total(going)))}
        </Button>
      </footer>
    </>
  )
}
