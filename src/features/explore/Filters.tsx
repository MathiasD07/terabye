import { SearchIcon } from 'lucide-react'

import { useI18n } from '../../i18n/context'
import { GROUPINGS, IDLES, MINS, SORTS, total } from '../../model/find'
import type { Filters as Values, Grouping, Sort } from '../../model/find'
import { LEVELS } from '../../model/types'
import type { Item, Kind } from '../../model/types'
import { cn } from '../../shared/cn'
import { LevelMark } from '../../shared/ui/level'
import { Pick } from '../../shared/ui/pick'
import { Segments } from '../../shared/ui/segments'

type Props = { filters: Values; by: Grouping; sort: Sort; projects: string[]; onChange: (part: Partial<Values>) => void; onGroup: (by: Grouping) => void; onSort: (sort: Sort) => void }

export function Filters({ filters, by, sort, projects, onChange, onGroup, onSort }: Props) {
  const { t } = useI18n()
  const text = t.explore
  return (
    <div className="flex flex-wrap items-center gap-x-1 gap-y-2">
      <Segments
        label={text.level}
        value={filters.level}
        onChange={level => onChange({ level })}
        options={[
          ['all', text.all],
          ...LEVELS.map(
            level =>
              [
                level,
                <>
                  <LevelMark level={level} />
                  {t.levels[level]}
                </>,
              ] as const,
          ),
        ]}
      />
      <span className="w-1" />
      {projects.length > 1 ? (
        <Pick
          label={text.project}
          value={filters.project}
          start="all"
          onChange={project => onChange({ project })}
          options={[['all', text.anyProject], ...projects.map(project => [project, project] as const)]}
        />
      ) : null}
      <Pick label={text.idle} value={filters.idle} start="0" onChange={idle => onChange({ idle })} options={IDLES.map(idle => [idle, text.idles[idle]] as const)} />
      <Pick label={text.min} value={filters.min} start="0" onChange={min => onChange({ min })} options={MINS.map(min => [min, text.mins[min]] as const)} />
      <span className="flex-1" />
      <Pick label={text.group} value={by} onChange={onGroup} options={GROUPINGS.map(one => [one, text.groups[one]] as const)} />
      <Pick label={text.sort} value={sort} onChange={onSort} options={SORTS.map(one => [one, text.sorts[one]] as const)} />
    </div>
  )
}

type KindProps = { items: readonly Item[]; value: Values['kind']; onChange: (kind: Values['kind']) => void }

/** A technology's shortcuts: its kinds and its worktrees, each with its size. */
export function KindChips({ items, value, onChange }: KindProps) {
  const { t, size } = useI18n()
  const kinds = [...new Set(items.map(({ kind }) => kind))].map((kind): [Kind | 'worktree', string, number] => [kind, t.kinds[kind].name, total(items.filter(item => item.kind === kind))])
  const copies = total(items.filter(item => item.worktree))
  const chips = [...kinds, ...(copies ? [['worktree', t.explore.worktrees, copies] satisfies [Kind | 'worktree', string, number]] : [])].toSorted((a, b) => b[2] - a[2])
  if (chips.length < 2) return null
  return (
    <div className="flex flex-wrap gap-1.5">
      {chips.map(([kind, name, bytes]) => (
        <button
          key={kind}
          type="button"
          aria-pressed={value === kind}
          onClick={() => onChange(value === kind ? 'all' : kind)}
          className={cn(
            'flex h-8 items-center gap-2 rounded-full px-3.5 shadow-[inset_0_0_0_1px_var(--line)] transition-colors hover:bg-wash',
            value === kind && 'bg-act text-act-ink shadow-none hover:bg-act/85',
          )}
        >
          {name}
          <span className={cn('tabular-nums', value === kind ? 'opacity-70' : 'text-soft')}>{size(bytes)}</span>
        </button>
      ))}
    </div>
  )
}

export function Search({ value, onChange }: { value: string; onChange: (text: string) => void }) {
  const { t } = useI18n()
  return (
    <label className="flex h-8 w-52 min-w-0 items-center gap-2 rounded-lg bg-wash px-2.5 focus-within:shadow-[inset_0_0_0_1.5px_var(--ring)]">
      <SearchIcon className="size-4 shrink-0 text-soft" />
      <input
        value={value}
        onChange={event => onChange(event.target.value)}
        placeholder={t.explore.search}
        aria-label={t.explore.search}
        className="min-w-0 flex-1 bg-transparent outline-none select-text placeholder:text-soft"
      />
    </label>
  )
}
