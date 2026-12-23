import type { Item, Note } from '../model/types'
import { make } from './make'

const build = make('rust', 'rustBuild')
const toolchain = make('rust', 'rustToolchain')
const modules = make('node', 'nodeModules')
const web = make('node', 'webBuild')
const packages = make('node', 'nodeCache')
const vendor = make('php', 'vendor')
const other = make('code', 'codeBuild')
const venv = make('python', 'venv')
const pip = make('python', 'pipCache')

const HARBOR = '~/code/harbor'
const mobile: Note = { code: 'mobileFormats', bytes: 1.2e9 }

/** A Rust build, split the way Cargo lays it out. */
const parts = (size: number): [string, number][] => [
  ['deps', size * 0.52],
  ['incremental', size * 0.27],
  ['build', size * 0.12],
  ['release', size * 0.09],
]

export const CODE: Item[] = [
  build('harbor', `${HARBOR}/target`, 14.2, { project: 'harbor', level: 'check', notes: [{ code: 'building' }, mobile], parts: parts(14.2) }),
  build('fix-sync', `${HARBOR}/.claude/worktrees/fix-sync/target`, 11.8, { project: 'harbor', worktree: 'fix-sync', idle: 9, notes: [mobile], parts: parts(11.8) }),
  build('new-sidebar', `${HARBOR}/.claude/worktrees/new-sidebar/target`, 8.6, { project: 'harbor', worktree: 'new-sidebar', idle: 23, notes: [mobile], parts: parts(8.6) }),
  build('sqlite-wal', `${HARBOR}/.claude/worktrees/sqlite-wal/target`, 6.1, { project: 'harbor', worktree: 'sqlite-wal', idle: 41, notes: [mobile], parts: parts(6.1) }),
  build('pixel-press', '~/code/pixel-press/target', 4.3, { project: 'pixel-press', idle: 64, parts: parts(4.3) }),
  build('grid-engine', '~/code/grid-engine/target', 2.7, { project: 'grid-engine', idle: 130, parts: parts(2.7) }),
  toolchain('nightly-2026-03-14', '~/.rustup/toolchains/nightly-2026-03-14', 1.6, { idle: 160 }),
  toolchain('1.88.0', '~/.rustup/toolchains/1.88.0', 1.4, { idle: 200 }),
  make('rust', 'cargoRegistry')('Cargo', '~/.cargo/registry', 2.1),

  other('tide-ios', '~/code/tide-ios/.build', 1.4, { idle: 48 }),
  make('code', 'codeCache')('Go', '~/Library/Caches/go-build', 2.3),

  modules('storefront', '~/code/storefront/node_modules', 1.9, { project: 'storefront', level: 'check', idle: 1 }),
  modules('old-landing', '~/code/old-landing/node_modules', 1.2, { project: 'old-landing', idle: 220 }),
  modules('docs-site', '~/code/docs-site/node_modules', 0.8, { project: 'docs-site', idle: 75 }),
  modules('harbor', `${HARBOR}/node_modules`, 0.6, { project: 'harbor', level: 'check' }),
  modules('fix-sync', `${HARBOR}/.claude/worktrees/fix-sync/node_modules`, 0.6, { project: 'harbor', worktree: 'fix-sync', idle: 9 }),
  web('storefront', '~/code/storefront/.next', 3.4, { project: 'storefront', idle: 1 }),
  web('docs-site', '~/code/docs-site/.next', 0.7, { project: 'docs-site', idle: 75 }),
  packages('pnpm', '~/Library/pnpm/store', 3.1),
  packages('npm', '~/.npm/_cacache', 2.6),
  make('node', 'testBrowsers')('Playwright', '~/Library/Caches/ms-playwright', 1.3, { idle: 52 }),

  vendor('tide-api', '~/code/tide-api/vendor', 0.4, { project: 'tide-api', level: 'check', idle: 3 }),
  vendor('old-shop', '~/code/old-shop/vendor', 0.3, { project: 'old-shop', idle: 210 }),
  make('php', 'composerCache')('Composer', '~/Library/Caches/composer', 0.9),
  make('php', 'projectLog')('laravel.log', '~/code/tide-api/storage/logs/laravel.log', 1.7, { project: 'tide-api', level: 'check' }),

  venv('signal-lab', '~/code/signal-lab/.venv', 5.8, { project: 'signal-lab', idle: 70 }),
  pip('pip', '~/Library/Caches/pip', 2.4, { idle: 20 }),
  pip('uv', '~/.cache/uv', 1.9, { idle: 6 }),
]
