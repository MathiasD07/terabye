import type { Reason, Step } from '../../core/core'
import type { Item, Kind } from '../../model/types'

/** What will really go: an app still open or an unconfirmed careful item stays in place. */

export const openApp = (item: Item) => item.notes.flatMap(note => (note.code === 'open' ? [note.app] : []))[0]

export type Answers = { quit: ReadonlySet<string>; confirmed: ReadonlySet<string> }

export function goes(item: Item, { quit, confirmed }: Answers) {
  const app = openApp(item)
  if (app && !quit.has(app)) return false
  return item.level !== 'careful' || confirmed.has(item.id)
}

export type Line = { kind: Kind; count: number; bytes: number }

export function linesOf(items: readonly Item[]): Line[] {
  const lines = new Map<Kind, Line>()
  for (const { kind, bytes } of items) {
    const line = lines.get(kind) ?? { kind, count: 0, bytes: 0 }
    lines.set(kind, { kind, count: line.count + 1, bytes: line.bytes + bytes })
  }
  return [...lines.values()].toSorted((a, b) => b.bytes - a.bytes)
}

/** The apps to quit, once each, with everything they hold back. */
export function openApps(items: readonly Item[], quit: ReadonlySet<string>): { app: string; bytes: number }[] {
  const apps = new Map<string, number>()
  for (const item of items) {
    const app = openApp(item)
    if (app && !quit.has(app)) apps.set(app, (apps.get(app) ?? 0) + item.bytes)
  }
  return [...apps].map(([app, bytes]) => ({ app, bytes })).toSorted((a, b) => b.bytes - a.bytes)
}

/** The same items, once this app is closed. */
export const withoutApp = (items: readonly Item[], app: string): Item[] => items.map(item => (openApp(item) === app ? { ...item, notes: item.notes.filter(note => note.code !== 'open') } : item))

export type Steps = ReadonlyMap<string, Step>

/** What is left to show after a cleanup: a half-deleted item keeps what it still weighs. */
export const after = (items: readonly Item[], steps: Steps): Item[] =>
  items.flatMap(item => {
    const step = steps.get(item.id)
    if (!step) return [item]
    return step.kept ? [{ ...item, bytes: Math.max(0, item.bytes - step.bytes) }] : []
  })

/** Why each item stayed: the engine refused it, or it was waiting for an app to quit or a confirmation. */
export const keptOf = (items: readonly Item[], going: readonly Item[], steps: Steps): { item: Item; reason: Reason }[] =>
  items.flatMap(item => {
    if (!going.includes(item)) return [{ item, reason: openApp(item) ? 'open' : 'unconfirmed' }]
    const step = steps.get(item.id)
    const reason = step ? step.kept : 'refused'
    return reason ? [{ item, reason }] : []
  })
