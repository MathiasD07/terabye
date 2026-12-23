import { createContext, use } from 'react'

import type { Rule, Run } from '../core/core'
import type { Steps } from '../features/clean/plan'
import type { Disk, Item, Project } from '../model/types'

export const PRECIOUS = ['trash', 'delete'] as const
/** Where things that cannot be recreated go. */
export type Precious = (typeof PRECIOUS)[number]

export type Phase = 'welcome' | 'scanning' | 'ready'

type Session = {
  phase: Phase
  items: Item[]
  disk: Disk
  projects: Project[]
  history: Run[]
  rules: Rule[]
  selected: ReadonlySet<string>
  /** The items shown in the cleanup dialog, while it is open. */
  review: Item[] | null
  scan: () => void
  welcome: () => void
  setItems: (items: Item[]) => void
  setRule: (rule: Rule) => void
  /** Why the last rule touched could not change. */
  refused: string | null
  toggle: (items: readonly Item[], on: boolean) => void
  clear: () => void
  open: (items: readonly Item[]) => void
  close: () => void
  precious: Precious
  setPrecious: (precious: Precious) => void
  /** An app was just closed: its items no longer say it is open. */
  closed: (app: string) => void
  /** A finished cleanup: what is gone leaves the lists, the disk and history are read again. */
  finish: (steps: Steps) => void
}

export const SessionContext = createContext<Session | null>(null)

export function useSession() {
  const session = use(SessionContext)
  if (!session) throw new Error('SessionProvider manquant')
  return session
}
