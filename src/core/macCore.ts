import { Channel, invoke } from '@tauri-apps/api/core'

import type { Item } from '../model/types'
import type { Core, Found, Step } from './core'

/** Finds arrive in batches, in milliseconds: the map has time to settle between two. */
const PACE = 700

let lastRun = 0

/** A scan's number: always greater than the previous one, even after the window reloads. */
const nextRun = () => {
  lastRun = Math.max(lastRun + 1, Date.now())
  return lastRun
}

/** The real engine, written in Rust. */
export const macCore: Core = {
  disk: () => invoke('disk'),
  history: () => invoke('history'),
  rules: () => invoke('rules'),
  saveRule: rule => invoke('save_rule', { rule }),
  saveLanguage: language => invoke('save_language', { language }),
  onNotice: clicked => void invoke('watch_notices', { clicked: new Channel<null>(clicked) }),
  ignored: () => invoke('ignored'),
  saveIgnored: folders => invoke('save_ignored', { folders }),
  scan: (found, signal) =>
    new Promise((done, fail) => {
      const run = nextRun()
      let waiting: Item[] = []
      const flush = () => {
        if (waiting.length) found({ items: waiting })
        waiting = []
      }
      const timer = setInterval(flush, PACE)
      const end = () => {
        clearInterval(timer)
        done()
      }
      const channel = new Channel<Found | 'done'>(batch => {
        if (signal.aborted) return
        if (batch === 'done') {
          flush()
          end()
        } else if ('items' in batch) waiting.push(...batch.items)
        else found(batch)
      })
      signal.addEventListener('abort', () => {
        void invoke('stop_scan', { run })
        end()
      })
      invoke('scan', { run, found: channel }).catch((error: unknown) => {
        clearInterval(timer)
        fail(new Error(String(error)))
      })
    }),
  clean: (items, { confirmed, definitive }, step) =>
    new Promise((done, fail) => {
      let left = items.length
      const channel = new Channel<Step>(one => {
        step(one)
        left -= 1
        // The command's answer can overtake its last messages: the last item is what ends it.
        if (!left) done()
      })
      invoke('clean', { ids: items.map(({ id }) => id), confirmed: [...confirmed], definitive, done: channel }).catch((error: unknown) => fail(new Error(String(error))))
    }),
  quit: app => invoke('quit', { app }),
  openTrash: () => invoke('open_trash'),
  reveal: id => invoke('reveal', { id }),
  pickFolder: () => invoke('pick_folder'),
  readsAll: () => invoke('reads_all'),
  openAccess: () => invoke('open_access'),
  reopen: () => invoke('reopen'),
  version: () => invoke('version'),
  findUpdate: () => invoke('find_update'),
  installUpdate: () => invoke('install_update'),
}
