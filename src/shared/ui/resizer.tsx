import { useRef } from 'react'
import type { KeyboardEvent } from 'react'

import { saveSide, setSide } from '../side'

const STEP = 16
const MIN = 320

/** `room` is what must be left for the rest of the screen. */
type Props = { label: string; room: number }

/** A panel's left edge: drag to widen it, double-click to restore its original width. */
export function Resizer({ label, room }: Props) {
  const grip = useRef<HTMLDivElement>(null)
  const from = useRef<{ x: number; width: number } | null>(null)
  const current = () => grip.current?.parentElement?.offsetWidth ?? MIN
  const resize = (width: number) => {
    const space = grip.current?.parentElement?.parentElement?.clientWidth ?? Infinity
    setSide(Math.round(Math.max(MIN, Math.min(width, space - room))))
  }
  const stop = () => {
    if (from.current) saveSide(current())
    from.current = null
  }
  const onKey = (event: KeyboardEvent) => {
    const step = { ArrowLeft: STEP, ArrowRight: -STEP }[event.key]
    if (!step) return
    event.preventDefault()
    resize(current() + step)
    saveSide(current())
  }
  return (
    <div
      ref={grip}
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
      tabIndex={0}
      className="absolute inset-y-0 -left-1 z-30 w-2 cursor-col-resize touch-none outline-none after:absolute after:inset-y-4 after:left-1/2 after:w-0.5 after:-translate-x-1/2 after:rounded-full after:transition-colors hover:after:bg-ink/25 focus-visible:after:bg-ring active:after:bg-ink/40"
      onPointerDown={event => {
        event.preventDefault()
        event.currentTarget.setPointerCapture(event.pointerId)
        from.current = { x: event.clientX, width: current() }
      }}
      onPointerMove={event => {
        if (from.current) resize(from.current.width - event.clientX + from.current.x)
      }}
      onPointerUp={stop}
      onPointerCancel={stop}
      onDoubleClick={() => saveSide(null)}
      onKeyDown={onKey}
    />
  )
}
