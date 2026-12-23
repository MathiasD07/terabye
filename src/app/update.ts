import { createContext, use } from 'react'

import type { Newer } from '../core/core'

export type UpdateState = {
  version: string
  newer: Newer | null
  /** Whether Terabye asks GitHub for new versions. */
  looks: boolean
  setLooks: (on: boolean) => void
  installing: boolean
  /** Why the last try failed. */
  failed: string | null
  install: () => void
}

export const UpdateContext = createContext<UpdateState | null>(null)

export function useUpdate() {
  const update = use(UpdateContext)
  if (!update) throw new Error('UpdateProvider is missing')
  return update
}
