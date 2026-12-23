import type { Item } from '../model/types'
import { make } from './make'

const image = make('docker', 'dockerImage')
const volume = make('docker', 'dockerVolume')
const database = make('docker', 'dockerDatabase')
const model = make('ai', 'aiModel')
const temp = make('ai', 'aiCache')
const cache = make('apps', 'appCache')
const update = make('apps', 'appUpdate')
const leftover = make('apps', 'appLeftover')

const PRECIOUS = { level: 'careful' } as const

export const SYSTEM: Item[] = [
  image('signal-lab:latest', 'signal-lab:latest', 9.7, { project: 'signal-lab', idle: 90 }),
  image('tide-api-app:latest', 'tide-api-app:latest', 4.8, { project: 'tide-api', level: 'check', idle: 48 }),
  image('node:20', 'node:20', 1.1, { idle: 160 }),
  image('postgres:15', 'postgres:15', 0.4, { idle: 160 }),
  make('docker', 'dockerCache')('Docker', 'docker buildx', 6.4, { idle: 2 }),
  database('old-shop_pgdata', 'old-shop_pgdata', 3.9, { ...PRECIOUS, project: 'old-shop', idle: 210, notes: [{ code: 'database', engine: 'PostgreSQL' }] }),
  database('tide-api_mysql', 'tide-api_mysql', 1.2, { ...PRECIOUS, project: 'tide-api', idle: 3, notes: [{ code: 'database', engine: 'MySQL' }] }),
  volume('old-shop_uploads', 'old-shop_uploads', 2.2, { ...PRECIOUS, project: 'old-shop', idle: 210 }),

  make('xcode', 'simulatorApps')('Field Notes', '~/Library/Developer/CoreSimulator/Devices', 18.6, { project: 'field-notes', idle: 1, notes: [{ code: 'orphans', count: 210 }] }),
  make('xcode', 'derivedData')('Field Notes', '~/Library/Developer/Xcode/DerivedData/FieldNotes', 5.2, { project: 'field-notes', idle: 1 }),
  make('xcode', 'deviceSupport')('iOS 17.4', '~/Library/Developer/Xcode/iOS DeviceSupport/17.4', 4.4, { idle: 190 }),
  make('xcode', 'simulator')('Apple TV 4K', '~/Library/Developer/CoreSimulator/Devices/AppleTV', 3.3, { level: 'check', idle: 85 }),

  make('android', 'emulator')('Pixel 8', '~/.android/avd/Pixel_8.avd', 8.2, { level: 'check', removal: 'trash', idle: 140 }),
  make('android', 'gradleCache')('Gradle', '~/.gradle/caches', 4.9, { idle: 140 }),

  model('mistral:7b', '~/.ollama/models/mistral', 4.1, { level: 'check', idle: 160 }),
  model('llama3.2', '~/.ollama/models/llama3.2', 4.9, { ...PRECIOUS, idle: 4 }),
  temp('Claude Code', '/private/tmp/claude', 4.1, { idle: 1 }),
  temp('Codex', '~/.codex/cache', 1.8, { idle: 12 }),
  make('ai', 'aiHistory')('Codex', '~/.codex/sessions', 1.2, { ...PRECIOUS, removal: 'trash', idle: 12 }),

  cache('Spotify', '~/Library/Caches/com.spotify.client', 7.2, { notes: [{ code: 'open', app: 'Spotify' }] }),
  cache('Slack', '~/Library/Application Support/Slack/Cache', 1.3, { notes: [{ code: 'open', app: 'Slack' }] }),
  cache('Notion', '~/Library/Application Support/Notion/Partitions', 1.1, { idle: 8 }),
  leftover('BlueStacks', '/Users/Shared/Library/Application Support/BlueStacks', 6.2, { level: 'check', removal: 'trash', idle: 300 }),
  leftover('PhpStorm', '~/Library/Application Support/JetBrains', 3.8, { level: 'check', removal: 'trash', idle: 180 }),
  update('Figma', '~/Library/Application Support/Figma/Updates', 1.7, { idle: 15 }),
  update('Warp', '~/Library/Application Support/dev.warp.Warp/autoupdate', 1.2, { idle: 11 }),
  make('apps', 'appClones')('Chrome', '/private/var/folders/com.google.Chrome.code_sign_clone', 0.1, { notes: [{ code: 'apparent', bytes: 173e9 }] }),

  make('macos', 'macInstaller')('macOS Ventura 13.4', '/Applications/Install macOS Ventura.app', 11.3, { removal: 'admin', idle: 900 }),
  make('macos', 'crashReport')('java_error.hprof', '~/java_error.hprof', 2.4, { level: 'check', removal: 'trash', idle: 180 }),
  make('macos', 'macLogs')('macOS', '~/Library/Logs', 0.7),
]
