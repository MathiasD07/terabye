/** What the scan finds. Same shapes as `crates/scan/src/model.rs`. */

/** From safest to most delicate: recreated on its own, worth a look, may lose something. */
export const LEVELS = ['safe', 'check', 'careful'] as const
export type Level = (typeof LEVELS)[number]

export const TECHS = ['rust', 'node', 'docker', 'xcode', 'android', 'php', 'python', 'ai', 'apps', 'macos', 'code'] as const
export type Tech = (typeof TECHS)[number]

export const KINDS = [
  'rustBuild',
  'rustToolchain',
  'cargoRegistry',
  'nodeModules',
  'nodeCache',
  'webBuild',
  'testBrowsers',
  'dockerImage',
  'dockerCache',
  'dockerVolume',
  'dockerDatabase',
  'derivedData',
  'simulatorApps',
  'simulator',
  'deviceSupport',
  'gradleCache',
  'emulator',
  'vendor',
  'composerCache',
  'projectLog',
  'venv',
  'pipCache',
  'aiCache',
  'aiHistory',
  'aiModel',
  'appCache',
  'appUpdate',
  'appLeftover',
  'appClones',
  'macInstaller',
  'macLogs',
  'crashReport',
  'codeBuild',
  'codeCache',
] as const
export type Kind = (typeof KINDS)[number]

/** What becomes of the item: deleted right away, moved to the Trash, or deleted with the Mac's password. */
export type Removal = 'delete' | 'trash' | 'admin'

/** What is out of the ordinary and changes the decision. */
export type Note =
  | { code: 'building' }
  | { code: 'running'; by?: string }
  | { code: 'open'; app: string }
  | { code: 'database'; engine: string }
  | { code: 'apparent'; bytes: number }
  | { code: 'mobileFormats'; bytes: number }
  | { code: 'orphans'; count: number }

/** The cleanups that can run on their own. */
export type RuleName = 'rust' | 'docker' | 'simulators' | 'caches' | 'sleepers'

export type Part = { name: string; bytes: number }

export type Item = {
  id: string
  tech: Tech
  kind: Kind
  name: string
  path: string
  /** The space really given back to the disk, shared copies deducted. */
  bytes: number
  level: Level
  removal: Removal
  /** Days since the last change; nothing when nobody records it, like Docker. */
  idle: number | null
  project?: string
  worktree?: string
  notes: Note[]
  parts: Part[]
  /** The automatic rule that takes care of this item. */
  rule?: RuleName
}

export type Project = { id: string; path: string; idle: number; unpushed: number; worktrees: number }

export type Disk = { total: number; free: number }
