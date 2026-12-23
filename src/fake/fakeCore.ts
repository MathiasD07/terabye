import type { Core, Rule, Run } from '../core/core'
import { total } from '../model/find'
import type { Project } from '../model/types'
import { CODE } from './code'
import { SYSTEM } from './system'

const wait = (ms: number) =>
  new Promise<void>(done => {
    setTimeout(done, ms)
  })

const PROJECTS: Project[] = [
  { id: 'harbor', path: '~/code/harbor', idle: 0, unpushed: 0, worktrees: 3 },
  { id: 'field-notes', path: '~/code/field-notes', idle: 1, unpushed: 0, worktrees: 0 },
  { id: 'signal-lab', path: '~/code/signal-lab', idle: 70, unpushed: 0, worktrees: 0 },
  { id: 'tide-api', path: '~/code/tide-api', idle: 3, unpushed: 2, worktrees: 0 },
  { id: 'old-shop', path: '~/code/old-shop', idle: 210, unpushed: 42, worktrees: 0 },
  { id: 'storefront', path: '~/code/storefront', idle: 1, unpushed: 0, worktrees: 0 },
  { id: 'pixel-press', path: '~/code/pixel-press', idle: 64, unpushed: 0, worktrees: 0 },
  { id: 'grid-engine', path: '~/code/grid-engine', idle: 130, unpushed: 0, worktrees: 0 },
  { id: 'docs-site', path: '~/code/docs-site', idle: 75, unpushed: 0, worktrees: 0 },
  { id: 'old-landing', path: '~/code/old-landing', idle: 220, unpushed: 0, worktrees: 0 },
]

let runs: Run[] = [
  { id: 'r5', days: 2, by: 'auto', bytes: 9.4e9, count: 4, trash: 0, techs: ['rust'] },
  { id: 'r4', days: 6, by: 'hand', bytes: 21.7e9, count: 38, trash: 3.1e9, techs: ['docker', 'apps', 'node'] },
  { id: 'r3', days: 9, by: 'auto', bytes: 12.8e9, count: 6, trash: 0, techs: ['rust', 'xcode'] },
  { id: 'r2', days: 16, by: 'auto', bytes: 7.2e9, count: 3, trash: 0, techs: ['rust'] },
  { id: 'r1', days: 24, by: 'hand', bytes: 44.8e9, count: 112, trash: 0, techs: ['docker', 'xcode', 'android', 'macos'] },
]

let rules: Rule[] = [
  { name: 'rust', on: true, every: 'monday', over: 10, last: { bytes: 9.4e9, days: 2 } },
  { name: 'simulators', on: true, every: 'day', over: 0, last: { bytes: 3.4e9, days: 9 } },
  { name: 'docker', on: false, every: 'month', over: 5 },
  { name: 'caches', on: false, every: 'month', over: 5 },
  { name: 'sleepers', on: false, every: 'monday', over: 0 },
]

/** The order the scan finds them in: neither by size nor by technology. */
const FOUND = [...CODE, ...SYSTEM].toSorted((a, b) => a.path.length - b.path.length || a.path.localeCompare(b.path))

let free = 23.4e9
let ignored: string[] = []
let access = false

/** A fake engine: same answers as the real one, without reading or deleting anything. */
export const fakeCore: Core = {
  disk: () => Promise.resolve({ total: 494e9, free }),
  history: () => Promise.resolve(runs),
  rules: () => Promise.resolve(rules),
  saveRule: rule => {
    rules = rules.map(one => (one.name === rule.name ? rule : one))
    return Promise.resolve()
  },
  ignored: () => Promise.resolve(ignored),
  saveIgnored: folders => {
    ignored = [...folders]
    return Promise.resolve()
  },
  scan: async (found, signal) => {
    found({ projects: PROJECTS })
    for (let at = 0; at < FOUND.length; at += 2) {
      // The scan moves step by step, as on a real disk.
      // oxlint-disable-next-line eslint/no-await-in-loop -- the wait stands for the duration
      await wait(110)
      if (signal.aborted) return
      found({ items: FOUND.slice(at, at + 2) })
    }
  },
  clean: async (items, { definitive }, step) => {
    for (const item of items) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- deletions follow one another
      await wait(60 + Math.min(420, item.bytes / 3e7))
      step({ id: item.id, bytes: item.bytes })
    }
    const trash = definitive ? 0 : total(items.filter(item => item.removal === 'trash'))
    const bytes = total(items) - trash
    free += bytes
    runs = [{ id: `r${runs.length + 1}`, days: 0, by: 'hand', bytes, count: items.length, trash, techs: [...new Set(items.map(({ tech }) => tech))] }, ...runs]
  },
  saveLanguage: () => Promise.resolve(),
  // In the console, `dispatchEvent(new Event('notice'))` plays a click.
  onNotice: clicked => window.addEventListener('notice', clicked),
  quit: () => wait(700).then(() => true),
  openTrash: () => Promise.resolve(),
  reveal: () => Promise.resolve(),
  pickFolder: () => Promise.resolve('~/Pictures'),
  readsAll: () => Promise.resolve(access),
  openAccess: () => Promise.resolve(),
  version: () => Promise.resolve('0.1.0'),
  // `?update` in the address shows what a new version looks like.
  findUpdate: () => Promise.resolve(new URLSearchParams(location.search).has('update') ? { version: '0.2.0' } : null),
  installUpdate: async () => {
    await wait(2500)
    throw new Error('busy')
  },
  reopen: () => {
    access = true
    return Promise.resolve()
  },
}

export const ALL_FOUND = FOUND
