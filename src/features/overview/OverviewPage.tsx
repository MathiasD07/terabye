import { useNavigate } from 'react-router'

import { useSession } from '../../app/session'
import { useI18n } from '../../i18n/context'
import { byLevel, isLocked, total } from '../../model/find'
import { LEVELS } from '../../model/types'
import { Button } from '../../shared/ui/button'
import { LevelMark } from '../../shared/ui/level'
import { Logo } from '../../shared/ui/logo'
import { Treemap } from './Treemap'

export function OverviewPage() {
  const { t, size } = useI18n()
  const { phase, items, open } = useSession()
  const go = useNavigate()
  const amounts = byLevel(items)
  const safe = items.filter(item => item.level === 'safe' && !isLocked(item))
  if (phase === 'ready' && !items.length)
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-4 pb-16">
        <Logo className="size-14" />
        <h1 className="text-xl font-semibold tracking-tight">{t.overview.empty}</h1>
      </div>
    )
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-5 px-7 pt-6 pb-7">
      <header className="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
        <h1 className="flex items-baseline gap-2.5">
          <span className="text-5xl font-semibold tracking-tighter">{size(total(items))}</span>
          <span className="text-base text-soft">{phase === 'scanning' ? t.scan.found : t.scan.reclaim}</span>
        </h1>
        {safe.length ? (
          <Button size="lg" disabled={phase === 'scanning'} onClick={() => open(safe)}>
            {t.overview.clean(size(total(safe)))}
          </Button>
        ) : null}
      </header>
      <div className="-mx-2 flex flex-wrap gap-1">
        {LEVELS.map(level => (
          <button key={level} type="button" onClick={() => void go(`/find/all?level=${level}`)} className="flex h-7 items-center gap-2 rounded-lg px-2 transition-colors hover:bg-wash">
            <LevelMark level={level} />
            {t.levels[level]}
            <span className="text-soft tabular-nums">{size(amounts[level])}</span>
          </button>
        ))}
      </div>
      <Treemap items={items} />
    </div>
  )
}
