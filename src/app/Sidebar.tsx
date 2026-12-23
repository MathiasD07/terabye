import { CalendarClockIcon, ChartColumnIcon, FolderGit2Icon, HistoryIcon, LayersIcon, SettingsIcon } from 'lucide-react'
import type { LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'
import { NavLink } from 'react-router'

import { useI18n } from '../i18n/context'
import { total } from '../model/find'
import { TECHS } from '../model/types'
import { cn } from '../shared/cn'
import { Hint } from '../shared/ui/hint'
import { TECH_ICON } from '../shared/ui/tech'
import { useMedia } from '../shared/useMedia'
import { useSession } from './session'
import { UpdateButton } from './UpdateButton'

type LinkProps = { to: string; icon: LucideIcon; label: string; amount?: string; wide: boolean }

function Entry({ to, icon: Icon, label, amount, wide }: LinkProps) {
  const link = (
    <NavLink
      to={to}
      end={to === '/'}
      aria-label={wide ? undefined : label}
      draggable={false}
      className={({ isActive }) =>
        cn(
          'flex h-8 items-center gap-2.5 rounded-lg px-2.5 text-soft transition-colors hover:bg-wash hover:text-ink [&_svg]:size-4',
          !wide && 'w-9 justify-center px-0',
          isActive && 'bg-ink/9 font-medium text-ink hover:bg-ink/9',
        )
      }
    >
      <Icon className="shrink-0" />
      {wide ? <span className="flex-1 truncate">{label}</span> : null}
      {wide && amount ? <span className="text-xs font-normal text-soft tabular-nums">{amount}</span> : null}
    </NavLink>
  )
  return wide ? (
    link
  ) : (
    <Hint side="right" text={amount ? `${label} · ${amount}` : label}>
      {link}
    </Hint>
  )
}

const Block = ({ title, wide, children }: { title?: string; wide: boolean; children: ReactNode }) => (
  <div className="grid gap-px">
    {title && wide ? <h2 className="px-2.5 pt-1 pb-1.5 text-xs font-medium text-soft">{title}</h2> : null}
    {children}
  </div>
)

/** Free space, always in sight. */
function FreeSpace({ wide }: { wide: boolean }) {
  const { t, size } = useI18n()
  const { disk } = useSession()
  const used = disk.total ? ((disk.total - disk.free) / disk.total) * 100 : 0
  const tight = disk.free < disk.total * 0.08
  return (
    <Hint side={wide ? 'top' : 'right'} text={t.overview.disk(size(disk.free), size(disk.total))}>
      <div className={cn('grid gap-1.5 rounded-lg', wide ? 'px-2.5 py-2' : 'w-9 px-1.5 py-2')}>
        {wide ? <span className="text-xs text-soft tabular-nums">{t.nav.free(size(disk.free))}</span> : null}
        <span className="flex h-1.5 overflow-hidden rounded-full bg-ink/10">
          <span style={{ width: `${used}%` }} className={cn('rounded-full transition-[width] duration-700', tight ? 'bg-warn' : 'bg-ink/55')} />
        </span>
      </div>
    </Hint>
  )
}

export function Sidebar() {
  const { t, size } = useI18n()
  const { items } = useSession()
  const wide = useMedia('(min-width: 900px)')
  const amounts = TECHS.map(tech => ({ tech, bytes: total(items.filter(item => item.tech === tech)) }))
    .filter(({ bytes }) => bytes > 0)
    .toSorted((a, b) => b.bytes - a.bytes)
  return (
    <nav className={cn('flex shrink-0 flex-col', wide ? 'w-60' : 'w-15')}>
      <div data-tauri-drag-region className="h-(--bar) shrink-0" />
      <div className={cn('flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto pt-2 pb-2 [scrollbar-width:none]', wide ? 'px-3' : 'items-center')}>
        <Block wide={wide}>
          <Entry wide={wide} to="/" icon={ChartColumnIcon} label={t.nav.overview} />
        </Block>
        {amounts.length ? (
          <Block wide={wide} title={t.nav.find}>
            <Entry wide={wide} to="/find/all" icon={LayersIcon} label={t.nav.all} amount={size(total(items))} />
            {amounts.map(({ tech, bytes }) => (
              <Entry key={tech} wide={wide} to={`/find/${tech}`} icon={TECH_ICON[tech]} label={t.techs[tech]} amount={size(bytes)} />
            ))}
          </Block>
        ) : null}
        <Block wide={wide} title={t.nav.follow}>
          <Entry wide={wide} to="/projects" icon={FolderGit2Icon} label={t.nav.projects} />
          <Entry wide={wide} to="/auto" icon={CalendarClockIcon} label={t.nav.auto} />
          <Entry wide={wide} to="/history" icon={HistoryIcon} label={t.nav.history} />
        </Block>
      </div>
      <div className={cn('grid gap-1 pb-3', wide ? 'px-3' : 'justify-items-center')}>
        <UpdateButton wide={wide} />
        <Entry wide={wide} to="/settings" icon={SettingsIcon} label={t.nav.settings} />
        <FreeSpace wide={wide} />
      </div>
    </nav>
  )
}
