import { mockIPC } from '@tauri-apps/api/mocks'
import type { Channel } from '@tauri-apps/api/core'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'

import { ALL_FOUND } from '../fake/fakeCore'
import type { Step } from './core'
import { macCore } from './macCore'

const ORDERS = { confirmed: new Set(['un']), definitive: false }

const hasChannel = (args: unknown): args is { done: Channel<Step> } => typeof args === 'object' && args !== null && 'done' in args

/** An engine that answers one message per item, and remembers what it was asked. */
function answering(steps: readonly Step[]) {
  const asked: unknown[] = []
  mockIPC((command, args) => {
    if (!hasChannel(args)) return
    const { done, ...rest } = args
    asked.push([command, rest])
    for (const step of steps) done.onmessage(step)
  })
  return asked
}

beforeEach(() => vi.stubGlobal('window', globalThis))
afterEach(() => vi.unstubAllGlobals())

it('gives the engine only identifiers, and ends on the last item', async () => {
  const items = ALL_FOUND.slice(0, 2)
  const steps = items.map(({ id, bytes }): Step => ({ id, bytes }))
  const asked = answering(steps)
  const seen = vi.fn<(step: Step) => void>()
  await macCore.clean(items, ORDERS, seen)
  expect(seen.mock.calls).toEqual(steps.map(step => [step]))
  expect(asked).toEqual([['clean', { ids: items.map(({ id }) => id), confirmed: ['un'], definitive: false }]])
})

it('reports a cleanup the engine refused', async () => {
  mockIPC(() => Promise.reject(new Error('already running')))
  await expect(macCore.clean(ALL_FOUND.slice(0, 1), ORDERS, vi.fn<() => void>())).rejects.toThrow('already running')
})
