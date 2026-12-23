import { FolderOpenIcon, LightbulbIcon, XIcon } from 'lucide-react'
import type { ReactNode } from 'react'

import { useSession } from '../../app/session'
import { useCore } from '../../core/core'
import { useI18n } from '../../i18n/context'
import { isLocked } from '../../model/find'
import type { Item } from '../../model/types'
import { Button } from '../../shared/ui/button'
import { FILL } from '../../shared/ui/fill'
import { Hint } from '../../shared/ui/hint'
import { LevelTag } from '../../shared/ui/level'
import { Resizer } from '../../shared/ui/resizer'
import { useMedia } from '../../shared/useMedia'
import { useNote } from './useNote'

const Part = ({ title, children }: { title: string; children: ReactNode }) => (
  <section>
    <h3 className="mb-1 text-xs text-soft">{title}</h3>
    {children}
  </section>
)

function Inside({ item }: { item: Item }) {
  const { t, size } = useI18n()
  const most = Math.max(...item.parts.map(part => part.bytes))
  return (
    <Part title={t.detail.inside}>
      <ul className="grid grid-cols-[minmax(0,1fr)] gap-2.5 pt-0.5">
        {item.parts.map(part => (
          <li key={part.name} className="grid grid-cols-[minmax(0,1fr)] gap-1">
            <span className="flex items-baseline justify-between gap-3">
              <span className="font-mono text-xs wrap-anywhere">{part.name}</span>
              <span className="shrink-0 text-xs tabular-nums">{size(part.bytes)}</span>
            </span>
            <span style={{ width: `${(part.bytes / most) * 100}%` }} className={`block h-1.5 rounded-[3px] ${FILL[item.level]}`} />
          </li>
        ))}
      </ul>
    </Part>
  )
}

/** How to make the item grow less from now on. */
function Advice({ item }: { item: Item }) {
  const { t, size } = useI18n()
  const formats = item.notes.find(note => note.code === 'mobileFormats')
  if (!formats) return null
  return (
    <section className="grid gap-2 rounded-xl bg-wash p-3.5">
      <h3 className="flex items-center gap-2 font-medium">
        <LightbulbIcon className="size-4" />
        {t.detail.advice}
      </h3>
      <p>{t.detail.mobileFormats(size(formats.bytes))}</p>
      <code className="rounded-md bg-card px-2.5 py-2 font-mono text-xs break-words shadow-lift select-text">crate-type = [&quot;staticlib&quot;, &quot;cdylib&quot;, &quot;rlib&quot;]</code>
      <p className="text-xs text-soft">{t.detail.mobileFormatsLine}</p>
    </section>
  )
}

/** Everything needed to decide about an item, next to the list. */
export function Detail({ item, onClose }: { item: Item; onClose: () => void }) {
  const { t, size, ago } = useI18n()
  const { selected, toggle } = useSession()
  const core = useCore()
  const say = useNote()
  const on = selected.has(item.id)
  const kind = t.kinds[item.kind]
  const notes = item.notes.filter(note => note.code !== 'mobileFormats' && note.code !== 'apparent')
  const apparent = item.notes.find(note => note.code === 'apparent')
  const wide = useMedia('(min-width: 1140px)')
  return (
    <aside
      aria-label={item.name}
      className="absolute inset-y-2 right-2 z-40 flex w-[min(var(--side),100%-1rem)] min-w-80 flex-col rounded-xl bg-card shadow-float @4xl/page:relative @4xl/page:inset-auto @4xl/page:my-2 @4xl/page:mr-2 @4xl/page:w-[min(var(--side),100%-24rem)] @4xl/page:shrink-0 @4xl/page:shadow-lift"
    >
      <Resizer label={t.detail.width} room={wide ? 384 : 16} />
      <header className="mt-1 flex h-12 shrink-0 items-center gap-1 pr-3 pl-5">
        <p className="flex min-w-0 flex-1 items-center gap-2 text-soft">
          <LevelTag level={item.level} />
          <span aria-hidden="true">·</span>
          <span className="truncate">{kind.name}</span>
        </p>
        <Button variant="ghost" size="icon" aria-label={t.detail.close} onClick={onClose}>
          <XIcon />
        </Button>
      </header>
      <div className="grid min-h-0 flex-1 auto-rows-max grid-cols-[minmax(0,1fr)] gap-6 overflow-x-hidden overflow-y-auto px-5 pb-8">
        <div>
          <h2 className="text-lg leading-snug font-semibold wrap-anywhere">{item.name}</h2>
          {item.path === item.name ? null : (
            <Hint text={t.detail.show}>
              <button type="button" onClick={() => void core.reveal(item.id)} className="mt-1 text-left font-mono text-xs wrap-anywhere text-soft transition-colors hover:text-ink">
                {item.path}
                <FolderOpenIcon className="ml-1.5 inline size-3.5 align-[-0.2em]" />
              </button>
            </Hint>
          )}
          <p className="mt-4 text-3xl font-semibold tracking-tight">{size(item.bytes)}</p>
          {notes.length ? <p className="mt-1 text-warn">{notes.map(note => say(note)).join(' · ')}</p> : null}
        </div>
        {item.parts.length ? <Inside item={item} /> : null}
        <Part title={t.detail.why}>
          <p>{kind.why}</p>
        </Part>
        <Part title={t.detail.after}>
          <p>{kind.after}</p>
          {apparent ? <p className="mt-2">{t.detail.apparent(size(apparent.bytes), size(item.bytes))}</p> : null}
        </Part>
        <Advice item={item} />
        <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1.5 [&_dd]:text-right [&_dt]:text-soft">
          {item.idle === null ? null : (
            <>
              <dt>{t.detail.used}</dt>
              <dd>{ago(item.idle)}</dd>
            </>
          )}
          <dt>{t.detail.removal}</dt>
          <dd>{t.detail.removals[item.removal]}</dd>
        </dl>
      </div>
      <footer className="border-t border-line p-3">
        <Button variant="secondary" size="lg" disabled={isLocked(item)} className="w-full" onClick={() => toggle([item], !on)}>
          {on ? t.detail.unselect : t.detail.select}
        </Button>
      </footer>
    </aside>
  )
}
