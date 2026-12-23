import { ChevronRightIcon, GitBranchIcon } from 'lucide-react'
import { AnimatePresence, motion } from 'motion/react'
import { useState } from 'react'
import { useNavigate } from 'react-router'

import { useSession } from '../../app/session'
import { useI18n } from '../../i18n/context'
import { byLevel, isLocked, sorted, total } from '../../model/find'
import type { Item, Project } from '../../model/types'
import { cn } from '../../shared/cn'
import { GROW } from '../../shared/motion'
import { Button } from '../../shared/ui/button'
import { Hint } from '../../shared/ui/hint'
import { LevelBar } from '../../shared/ui/level'
import { Page } from '../../shared/ui/page'
import { ItemRow } from '../explore/ItemRow'

type Props = { project: Project; items: Item[]; most: number }

/** A project and everything it takes up, anywhere on the Mac. */
function ProjectCard({ project, items, most }: Props) {
  const { t, size, ago } = useI18n()
  const { toggle } = useSession()
  const go = useNavigate()
  const [open, setOpen] = useState(false)
  const bytes = total(items)
  // Putting to sleep touches neither data nor a running build.
  const asleep = items.filter(item => item.level !== 'careful' && !isLocked(item))
  return (
    <li className="group/card overflow-hidden rounded-xl bg-card shadow-lift">
      <div className="relative flex min-h-16 items-center gap-4 px-4 py-3 transition-colors hover:bg-wash">
        <button type="button" aria-expanded={open} aria-label={project.id} onClick={() => setOpen(!open)} className="absolute inset-0" />
        <ChevronRightIcon className={cn('size-4 shrink-0 text-soft transition-transform', open && 'rotate-90')} />
        <div className="min-w-0 flex-1">
          <p className="flex items-center gap-2.5">
            <span className="truncate font-semibold">{project.id}</span>
            {project.worktrees ? (
              <span className="flex items-center gap-1 text-xs whitespace-nowrap text-soft">
                <GitBranchIcon className="size-3" />
                {t.projects.worktrees(project.worktrees)}
              </span>
            ) : null}
            {project.unpushed ? <span className="truncate text-xs text-warn">{t.projects.unpushed(project.unpushed)}</span> : null}
          </p>
          <p className="truncate text-xs text-soft">{ago(project.idle)}</p>
        </div>
        {asleep.length ? (
          <Hint text={t.projects.sleepHint}>
            <Button variant="secondary" size="sm" className="relative opacity-0 group-hover/card:opacity-100 focus-visible:opacity-100" onClick={() => toggle(asleep, true)}>
              {t.projects.sleep}
            </Button>
          </Hint>
        ) : null}
        <LevelBar amounts={byLevel(items)} most={most} className="w-32 shrink-0 @max-2xl/page:hidden" />
        <span className="w-16 shrink-0 text-right font-medium tabular-nums">{size(bytes)}</span>
      </div>
      <AnimatePresence initial={false}>
        {open ? (
          <motion.ul {...GROW} className="@container/rows px-1 pb-1">
            {sorted(items, 'size').map(item => (
              <ItemRow key={item.id} item={item} by="project" most={most} onOpen={() => void go(`/find/${item.tech}?item=${encodeURIComponent(item.id)}`)} />
            ))}
          </motion.ul>
        ) : null}
      </AnimatePresence>
    </li>
  )
}

export function ProjectsPage() {
  const { t } = useI18n()
  const { projects, items } = useSession()
  const rows = projects
    .map(project => ({ project, items: items.filter(item => item.project === project.id) }))
    .filter(row => row.items.length)
    .toSorted((a, b) => total(b.items) - total(a.items))
  const most = Math.max(...rows.map(row => total(row.items)))
  return (
    <Page title={t.nav.projects}>
      {rows.length ? null : <p className="py-24 text-center text-soft">{t.overview.empty}</p>}
      <ul className="grid grid-cols-[minmax(0,1fr)] gap-2.5 pb-10">
        {rows.map(row => (
          <ProjectCard key={row.project.id} {...row} most={most} />
        ))}
      </ul>
    </Page>
  )
}
