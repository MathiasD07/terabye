import type { Item, Kind, Level, Removal, RuleName, Tech } from '../model/types'

const GB = 1e9

type Rest = Partial<Pick<Item, 'project' | 'worktree' | 'notes'>> & { idle?: number; level?: Level; removal?: Removal; parts?: [string, number][] }

const RULES: Partial<Record<Kind, RuleName>> = {
  rustBuild: 'rust',
  dockerCache: 'docker',
  simulatorApps: 'simulators',
  nodeCache: 'caches',
  composerCache: 'caches',
  pipCache: 'caches',
  gradleCache: 'caches',
  cargoRegistry: 'caches',
  codeCache: 'caches',
}
const PACKAGES = new Set<Kind>(['nodeModules', 'vendor', 'venv', 'codeBuild'])

/** A fake item; sizes are in GB. Unless stated otherwise, it is recreated on its own, except what a project needs to run. */
export const make =
  (tech: Tech, kind: Kind) =>
  (name: string, path: string, size: number, { idle = 0, level = PACKAGES.has(kind) ? 'check' : 'safe', removal = 'delete', notes = [], parts = [], ...rest }: Rest = {}): Item => ({
    id: `${kind}:${path}`,
    tech,
    kind,
    name,
    path,
    bytes: size * GB,
    level,
    removal,
    idle,
    notes,
    rule: PACKAGES.has(kind) && idle >= 90 ? 'sleepers' : RULES[kind],
    parts: parts.map(([part, bytes]) => ({ name: part, bytes: bytes * GB })),
    ...rest,
  })
