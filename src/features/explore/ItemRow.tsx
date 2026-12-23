import { GitBranchIcon } from 'lucide-react'

import { useSession } from '../../app/session'
import { useI18n } from '../../i18n/context'
import { isLocked } from '../../model/find'
import type { Grouping } from '../../model/find'
import type { Item } from '../../model/types'
import { cn } from '../../shared/cn'
import { Check } from '../../shared/ui/check'
import { LevelBar } from '../../shared/ui/level'
import { NoteTag } from './NoteTag'

type Props = {
  item: Item
  /** What the group title already says: the row does not repeat it. */
  by?: Grouping
  most: number
  active?: boolean
  onOpen: () => void
}

export function ItemRow({ item, by = 'none', most, active = false, onOpen }: Props) {
  const { t, size, ago } = useI18n()
  const { selected, toggle } = useSession()
  const kind = t.kinds[item.kind].name
  // Within its project, an item is known by its kind; a worktree keeps its name.
  const plain = by === 'project' && !item.worktree
  const on = selected.has(item.id)
  return (
    <li className={cn('group relative flex h-13 items-center gap-3 rounded-lg px-3 transition-colors hover:bg-wash', on && 'bg-ink/5', active && 'bg-ink/9 hover:bg-ink/9')}>
      <button type="button" aria-label={item.name} onClick={onOpen} className="absolute inset-0 rounded-lg" />
      <Check label={t.explore.pick(item.name)} checked={on} disabled={isLocked(item)} onChange={next => toggle([item], next)} className="relative" />
      <div className="min-w-0 flex-1">
        <p className="flex items-center gap-2">
          {item.worktree ? <GitBranchIcon aria-label={t.detail.worktree} className="-mr-0.5 size-3.5 shrink-0 text-soft" /> : null}
          <span className="truncate font-medium">{plain ? kind : item.name}</span>
          {plain || by === 'kind' ? null : <span className="truncate text-xs text-soft">{kind}</span>}
          <NoteTag item={item} />
        </p>
        {item.path === item.name ? null : <p className="truncate font-mono text-xs text-soft">{item.path}</p>}
      </div>
      <span className="w-28 shrink-0 text-right text-xs text-soft @max-xl/rows:hidden">{item.idle === null ? null : ago(item.idle)}</span>
      <LevelBar amounts={{ safe: 0, check: 0, careful: 0, [item.level]: item.bytes }} most={most} className="w-20 shrink-0 @max-md/rows:hidden" />
      <span className="w-16 shrink-0 text-right font-medium tabular-nums">{size(item.bytes)}</span>
    </li>
  )
}
