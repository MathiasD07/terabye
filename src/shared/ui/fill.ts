import type { Level } from '../../model/types'

/** A level reads the same everywhere: the freed-space color, safe; gray, to check; hollow, careful. */
export const FILL: Record<Level, string> = { safe: 'bg-freed', check: 'bg-half', careful: 'shadow-[inset_0_0_0_1.5px_var(--ink)]' }
