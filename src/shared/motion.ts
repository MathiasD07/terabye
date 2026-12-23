import type { Transition } from 'motion/react'

/** The app's motion: short, no bounce. */
const EASE = [0.2, 0, 0, 1] as const

export const QUICK: Transition = { duration: 0.16, ease: EASE }

export const SOFT: Transition = { duration: 0.32, ease: EASE }

/** A row that opens and closes in place. */
export const GROW = { initial: { height: 0, opacity: 0 }, animate: { height: 'auto', opacity: 1 }, exit: { height: 0, opacity: 0 }, transition: SOFT, style: { overflow: 'hidden' } } as const
