import { cn } from '../cn'

const BITS = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(at => ({ at, x: at % 3, y: Math.floor(at / 3) }))

/** Eight bits, one byte, and the extra one leaving. */
export const Logo = ({ className }: { className?: string }) => (
  <svg viewBox="0 0 36 36" aria-hidden="true" className={cn('size-6', className)}>
    {BITS.map(({ at, x, y }) =>
      at === 2 ? (
        <rect key={at} x="26.5" y="1.5" width="8" height="8" rx="2.2" fill="var(--freed)" />
      ) : (
        <rect key={at} x={2 + x * 10.5} y={5 + y * 10.5} width="9" height="9" rx="2.2" fill="currentColor" />
      ),
    )}
  </svg>
)
