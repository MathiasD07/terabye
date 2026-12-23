import { describe, expect, it } from 'vitest'

import { ALL_FOUND } from '../../fake/fakeCore'
import { total } from '../../model/find'
import { after, goes, keptOf, linesOf, openApp, openApps, withoutApp } from './plan'

const NOTHING = { quit: new Set<string>(), confirmed: new Set<string>() }

describe('goes', () => {
  it('keeps the cache of an open app until it is closed', () => {
    const spotify = ALL_FOUND.filter(item => openApp(item) === 'Spotify')
    expect(spotify.map(item => goes(item, NOTHING))).toEqual([false])
    expect(spotify.map(item => goes(item, { ...NOTHING, quit: new Set(['Spotify']) }))).toEqual([true])
  })

  it('never deletes a database without confirmation', () => {
    const databases = ALL_FOUND.filter(item => item.kind === 'dockerDatabase')
    expect(databases.length).toBeGreaterThan(0)
    expect(databases.some(item => goes(item, NOTHING))).toBe(false)
  })
})

it('sums up by kind without losing a byte', () => {
  const lines = linesOf(ALL_FOUND)
  expect(lines.reduce((sum, line) => sum + line.bytes, 0)).toBeCloseTo(total(ALL_FOUND), 0)
  expect(new Set(lines.map(line => line.kind)).size).toBe(lines.length)
})

it('asks only once to quit an app that holds several items', () => {
  const spotify = ALL_FOUND.filter(item => openApp(item) === 'Spotify')
  const twice = [...spotify, ...spotify]
  expect(openApps(twice, new Set())).toEqual([{ app: 'Spotify', bytes: total(twice) }])
  expect(openApps(twice, new Set(['Spotify']))).toEqual([])
})

it('holds nothing back once the app is closed', () => {
  const closed = withoutApp(ALL_FOUND, 'Spotify')
  expect(closed.some(item => openApp(item) === 'Spotify')).toBe(false)
  expect(total(closed)).toBe(total(ALL_FOUND))
})

describe('after a cleanup', () => {
  const [whole, half, stuck, silent, other] = ALL_FOUND
  const going = [whole, half, stuck, silent]
  const steps = new Map([
    [whole.id, { id: whole.id, bytes: whole.bytes }],
    [half.id, { id: half.id, bytes: half.bytes / 2, kept: 'used' as const }],
    [stuck.id, { id: stuck.id, bytes: 0, kept: 'refused' as const }],
  ])

  it('keeps a half-deleted item with what it still weighs', () => {
    expect(after([...going, other], steps)).toEqual([{ ...half, bytes: half.bytes / 2 }, stuck, silent, other])
  })

  it('tells what was waiting for an app to quit or a confirmation', () => {
    const spotify = ALL_FOUND.filter(item => openApp(item) === 'Spotify')
    const databases = ALL_FOUND.filter(item => item.kind === 'dockerDatabase').slice(0, 1)
    expect(keptOf([...spotify, ...databases], [], steps).map(({ reason }) => reason)).toEqual(['open', 'unconfirmed'])
  })

  it('tells why each one stayed, even without an answer from the engine', () => {
    expect(keptOf(going, going, steps).map(({ reason }) => reason)).toEqual(['used', 'refused', 'refused'])
  })
})
