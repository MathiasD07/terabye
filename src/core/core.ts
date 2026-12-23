import { createContext, use } from 'react'

import type { Lang } from '../i18n/format'
import type { Disk, Item, Project, RuleName } from '../model/types'

/** A past cleanup; `trash` is what still waits in the Trash. */
export type Run = { id: string; days: number; by: 'hand' | 'auto'; bytes: number; count: number; trash: number; techs: Item['tech'][] }

export const EVERY = ['day', 'monday', 'month'] as const
/** An automatic rule; `over` is the threshold in GB, 0 for always. */
export type Rule = { name: RuleName; on: boolean; every: (typeof EVERY)[number]; over: number; last?: { bytes: number; days: number } }

/** What the scan brings back, as it goes. */
export type Found = { items: Item[] } | { projects: Project[] }

export type Reason = 'used' | 'open' | 'changed' | 'refused' | 'cancelled' | 'unconfirmed'
/** What became of an item; `kept` says why some of it is left. */
export type Step = { id: string; bytes: number; kept?: Reason }
/** `confirmed`: the careful items accepted one by one; `definitive`: nothing goes to the Trash. */
export type Orders = { confirmed: ReadonlySet<string>; definitive: boolean }

export type Newer = { version: string }

/** The only way to the engine: a screen does not know whether it is real or fake. */
export type Core = {
  disk: () => Promise<Disk>
  history: () => Promise<Run[]>
  rules: () => Promise<Rule[]>
  /** Fails with `moved` when the app is not in Applications yet. */
  saveRule: (rule: Rule) => Promise<void>
  /** The language of the notifications, which the engine writes on its own. */
  saveLanguage: (language: Lang) => Promise<void>
  /** Called at each click on a notification, the one that opened the app included. */
  onNotice: (clicked: () => void) => void
  /** The folders never scanned, written as on screen. */
  ignored: () => Promise<string[]>
  saveIgnored: (folders: readonly string[]) => Promise<void>
  scan: (found: (batch: Found) => void, signal: AbortSignal) => Promise<void>
  /** Deletes one by one and says what becomes of each. */
  clean: (items: readonly Item[], orders: Orders, step: (step: Step) => void) => Promise<void>
  /** Asks an app to quit; false if it stays open. */
  quit: (app: string) => Promise<boolean>
  openTrash: () => Promise<void>
  /** Shows an item in Finder. */
  reveal: (id: string) => Promise<void>
  /** A folder chosen by the user, or nothing if they cancel. */
  pickFolder: () => Promise<string | null>
  /** macOS lets every folder be read. */
  readsAll: () => Promise<boolean>
  openAccess: () => Promise<void>
  /** Closes the app and opens it again: macOS only applies the permission then. */
  reopen: () => Promise<void>
  /** The version of this app. */
  version: () => Promise<string>
  /** The version published after this one, or nothing. */
  findUpdate: () => Promise<Newer | null>
  /** Installs it and reopens the app. Fails with `moved` when the app is not in Applications yet, `busy` during a cleanup. */
  installUpdate: () => Promise<void>
}

export const CoreContext = createContext<Core | null>(null)

export function useCore() {
  const core = use(CoreContext)
  if (!core) throw new Error('CoreContext manquant')
  return core
}
