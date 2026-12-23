import { useI18n } from '../../i18n/context'
import type { Level } from '../../model/types'
import { cn } from '../cn'
import { FILL } from './fill'

export const LevelMark = ({ level, className }: { level: Level; className?: string }) => <span aria-hidden="true" className={cn('size-2.5 shrink-0 rounded-[3px]', FILL[level], className)} />

export function LevelTag({ level }: { level: Level }) {
  const { t } = useI18n()
  return (
    <span className="flex items-center gap-1.5 whitespace-nowrap">
      <LevelMark level={level} />
      {t.levels[level]}
    </span>
  )
}

/** A bar of compared sizes, split by level. */
export const LevelBar = ({ amounts, most, className }: { amounts: Record<Level, number>; most: number; className?: string }) => (
  <span aria-hidden="true" className={cn('flex h-2 gap-0.5', className)}>
    {(['safe', 'check', 'careful'] as const).map(level =>
      amounts[level] ? <span key={level} style={{ width: `${Math.max(level === 'careful' ? 7 : 1.5, (amounts[level] / most) * 100)}%` }} className={cn('rounded-[3px]', FILL[level])} /> : null,
    )}
  </span>
)
