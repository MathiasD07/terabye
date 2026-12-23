import { describe, expect, it } from 'vitest'

import { byLevel, grouped, isFiltered, isLocked, matches, NO_FILTER, sorted } from './find'
import type { Item } from './types'

const item = (over: Partial<Item>): Item => ({
  id: 'a',
  tech: 'rust',
  kind: 'rustBuild',
  name: 'target',
  path: '~/code/harbor/target',
  bytes: 5e9,
  level: 'safe',
  removal: 'delete',
  idle: 10,
  notes: [],
  parts: [],
  ...over,
})

describe('matches', () => {
  it('keeps everything without a filter', () => {
    expect(matches(item({}), NO_FILTER)).toBe(true)
    expect(isFiltered(NO_FILTER)).toBe(false)
  })

  it('filters by level, age and size', () => {
    expect(matches(item({}), { ...NO_FILTER, level: 'careful' })).toBe(false)
    expect(matches(item({ idle: 6 }), { ...NO_FILTER, idle: '7' })).toBe(false)
    expect(matches(item({ idle: 7 }), { ...NO_FILTER, idle: '7' })).toBe(true)
    expect(matches(item({ bytes: 9e7 }), { ...NO_FILTER, min: '100' })).toBe(false)
  })

  it('isolates worktrees, whatever their kind', () => {
    expect(matches(item({}), { ...NO_FILTER, kind: 'worktree' })).toBe(false)
    expect(matches(item({ worktree: 'fix-sync' }), { ...NO_FILTER, kind: 'worktree' })).toBe(true)
  })

  it('searches the name, the path and the project', () => {
    expect(matches(item({}), { ...NO_FILTER, text: ' HARBOR ' })).toBe(true)
    expect(matches(item({}), { ...NO_FILTER, text: 'docker' })).toBe(false)
  })
})

describe('grouped', () => {
  it('sorts groups by size and ends with what has no project', () => {
    const items = [item({ bytes: 9e9 }), item({ project: 'small', bytes: 1e9 }), item({ project: 'big', bytes: 3e9 }), item({ project: 'big', bytes: 2e9 })]
    expect(grouped(items, 'project', 'size').map(group => [group.key, group.bytes])).toEqual([
      ['big', 5e9],
      ['small', 1e9],
      ['', 9e9],
    ])
  })
})

it('sorts from oldest to newest when asked', () => {
  expect(sorted([item({ idle: 1 }), item({ idle: 40 })], 'idle').map(({ idle }) => idle)).toEqual([40, 1])
})

it('adds up the space by level', () => {
  expect(byLevel([item({}), item({ level: 'careful', bytes: 2 })])).toEqual({ safe: 5e9, check: 0, careful: 2 })
})

it('locks a build in progress', () => {
  expect(isLocked(item({ notes: [{ code: 'building' }] }))).toBe(true)
  expect(isLocked(item({ notes: [{ code: 'open', app: 'Slack' }] }))).toBe(false)
})
