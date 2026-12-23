import { useState } from 'react'
import { useSearchParams } from 'react-router'

import { useSession } from '../../app/session'
import { useI18n } from '../../i18n/context'
import { grouped, isFiltered, isLocked, matches, NO_FILTER, total } from '../../model/find'
import type { Filters as Values, Group, Grouping, Sort } from '../../model/find'
import { LEVELS } from '../../model/types'
import type { Item, Tech } from '../../model/types'
import { Button } from '../../shared/ui/button'
import { Check } from '../../shared/ui/check'
import { Detail } from './Detail'
import { Filters, KindChips, Search } from './Filters'
import { ItemRow } from './ItemRow'

type SectionProps = { group: Group; by: Grouping; most: number; openId: string | null; onOpen: (id: string) => void }

function Section({ group, by, most, openId, onOpen }: SectionProps) {
  const { t, size } = useI18n()
  const { selected, toggle } = useSession()
  const [first] = group.items
  const free = group.items.filter(item => !isLocked(item))
  const chosen = free.filter(item => selected.has(item.id)).length
  const name = by === 'kind' && first ? t.kinds[first.kind].name : group.key || t.explore.noProject
  return (
    <section>
      {by === 'none' ? null : (
        <h2 className="sticky top-0 z-10 flex h-10 items-center gap-3 bg-page px-3">
          <Check
            label={t.explore.pick(name)}
            checked={chosen > 0 && chosen === free.length}
            mixed={chosen > 0 && chosen < free.length}
            disabled={!free.length}
            onChange={() => toggle(free, chosen < free.length)}
          />
          <span className="flex-1 truncate font-semibold">{name}</span>
          <span className="text-soft tabular-nums">{size(group.bytes)}</span>
        </h2>
      )}
      <ul className="@container/rows grid grid-cols-[minmax(0,1fr)] gap-px">
        {group.items.map(item => (
          <ItemRow key={item.id} item={item} by={group.key ? by : 'none'} most={most} active={item.id === openId} onOpen={() => onOpen(item.id)} />
        ))}
      </ul>
    </section>
  )
}

/** The best grouping to start with: by project when the technology lives in projects. */
function firstGrouping(items: readonly Item[], tech: Tech | null): Grouping {
  if (tech === null) return 'none'
  return items.filter(item => item.project).length > items.length / 2 ? 'project' : 'kind'
}

/** The list of a technology, or of everything: filter, choose, understand. */
export function ExplorePage({ tech }: { tech: Tech | null }) {
  const { t, size } = useI18n()
  const { items } = useSession()
  const [params, setParams] = useSearchParams()
  const [filters, setFilters] = useState<Values>(() => ({ ...NO_FILTER, level: LEVELS.find(level => level === params.get('level')) ?? 'all' }))
  const mine = items.filter(item => !tech || item.tech === tech)
  const [picked, setPicked] = useState<Grouping | null>(null)
  const [sort, setSort] = useState<Sort>('size')
  const by = picked ?? firstGrouping(mine, tech)
  const shown = mine.filter(item => matches(item, filters))
  const openId = params.get('item')
  const open = mine.find(item => item.id === openId)
  const change = (part: Partial<Values>) => setFilters(before => ({ ...before, ...part }))
  const show = (id: string | null) => setParams(id && id !== openId ? { item: id } : {}, { replace: true })
  const projects = [...new Set(mine.flatMap(item => item.project ?? []))].toSorted((a, b) => a.localeCompare(b))
  return (
    <div className="flex min-h-0 min-w-0 flex-1">
      <div className="min-h-0 min-w-0 flex-1 overflow-y-auto">
        <div className="px-7 pt-6 pb-24">
          <header className="flex items-center justify-between gap-4">
            <h1 className="flex items-baseline gap-2.5 text-2xl font-semibold tracking-tight whitespace-nowrap">
              {tech ? t.techs[tech] : t.nav.all}
              <span className="text-base font-normal tracking-normal text-soft tabular-nums">{size(total(shown))}</span>
            </h1>
            <Search value={filters.text} onChange={text => change({ text })} />
          </header>
          <div className="mt-4 mb-3 grid gap-3">
            {tech ? <KindChips items={mine} value={filters.kind} onChange={kind => change({ kind })} /> : null}
            <Filters filters={filters} by={by} sort={sort} projects={projects} onChange={change} onGroup={setPicked} onSort={setSort} />
          </div>
          {shown.length ? (
            <div className="-mx-3 grid grid-cols-[minmax(0,1fr)] gap-4">
              {grouped(shown, by, sort).map(group => (
                <Section key={group.key} group={group} by={by} most={Math.max(...shown.map(item => item.bytes))} openId={openId} onOpen={show} />
              ))}
            </div>
          ) : (
            <div className="grid justify-items-center gap-3 py-24 text-soft">
              {isFiltered(filters) ? t.explore.nothing : t.overview.empty}
              {isFiltered(filters) ? (
                <Button variant="secondary" onClick={() => setFilters(NO_FILTER)}>
                  {t.explore.reset}
                </Button>
              ) : null}
            </div>
          )}
        </div>
      </div>
      {open ? <Detail item={open} onClose={() => show(null)} /> : null}
    </div>
  )
}
