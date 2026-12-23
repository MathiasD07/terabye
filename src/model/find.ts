import type { Item, Kind, Level } from './types'

/** Filter, group and sort items: pure rules, shared by every screen. */

export const IDLES = ['0', '7', '30', '90'] as const
export type Idle = (typeof IDLES)[number]

export const MINS = ['0', '100', '1000'] as const
/** Minimum size, in MB. */
export type Min = (typeof MINS)[number]

export const GROUPINGS = ['project', 'kind', 'none'] as const
export type Grouping = (typeof GROUPINGS)[number]

export const SORTS = ['size', 'idle'] as const
export type Sort = (typeof SORTS)[number]

export type Filters = { level: Level | 'all'; kind: Kind | 'worktree' | 'all'; project: string; idle: Idle; min: Min; text: string }

export const NO_FILTER: Filters = { level: 'all', kind: 'all', project: 'all', idle: '0', min: '0', text: '' }

const FIELDS = ['level', 'kind', 'project', 'idle', 'min', 'text'] as const satisfies readonly (keyof Filters)[]

export const isFiltered = (filters: Filters) => FIELDS.some(field => filters[field] !== NO_FILTER[field])

export const total = (items: readonly Item[]) => items.reduce((sum, item) => sum + item.bytes, 0)

/** What a build or a program is using right now cannot be selected. */
export const isLocked = (item: Item) => item.notes.some(note => note.code === 'building' || note.code === 'running')

export function matches(item: Item, { level, kind, project, idle, min, text }: Filters) {
  if (level !== 'all' && item.level !== level) return false
  if (kind === 'worktree' ? !item.worktree : kind !== 'all' && item.kind !== kind) return false
  if (project !== 'all' && item.project !== project) return false
  if ((item.idle ?? 0) < Number(idle) || item.bytes < Number(min) * 1e6) return false
  const wanted = text.trim().toLowerCase()
  return !wanted || [item.name, item.path, item.project ?? '', item.worktree ?? ''].some(field => field.toLowerCase().includes(wanted))
}

/** An unknown date comes after all others. */
const age = (item: Item) => item.idle ?? -1

export const sorted = (items: readonly Item[], sort: Sort) => items.toSorted((a, b) => (sort === 'idle' && age(a) !== age(b) ? age(b) - age(a) : b.bytes - a.bytes))

export type Group = { key: string; items: Item[]; bytes: number }

/** The groups, largest first; what has no project comes last. */
export function grouped(items: readonly Item[], by: Grouping, sort: Sort): Group[] {
  const keyOf = (item: Item) => (by === 'none' ? '' : by === 'kind' ? item.kind : (item.project ?? ''))
  const groups = new Map<string, Item[]>()
  for (const item of sorted(items, sort)) {
    const key = keyOf(item)
    groups.set(key, [...(groups.get(key) ?? []), item])
  }
  return [...groups].map(([key, list]) => ({ key, items: list, bytes: total(list) })).toSorted((a, b) => Number(!a.key) - Number(!b.key) || b.bytes - a.bytes)
}

export const byLevel = (items: readonly Item[]): Record<Level, number> => ({
  safe: total(items.filter(item => item.level === 'safe')),
  check: total(items.filter(item => item.level === 'check')),
  careful: total(items.filter(item => item.level === 'careful')),
})
