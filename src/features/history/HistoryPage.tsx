import { useSession } from '../../app/session'
import { useCore } from '../../core/core'
import { useI18n } from '../../i18n/context'
import { cn } from '../../shared/cn'
import { Button } from '../../shared/ui/button'
import { Page } from '../../shared/ui/page'

export function HistoryPage() {
  const { t, size, ago } = useI18n()
  const { history } = useSession()
  const core = useCore()
  const most = Math.max(1, ...history.map(run => run.bytes))
  if (!history.length)
    return (
      <Page title={t.nav.history}>
        <p className="py-24 text-center text-soft">{t.history.empty}</p>
      </Page>
    )
  return (
    <Page title={t.nav.history}>
      <p className="mb-6 flex items-baseline gap-2.5">
        <span className="text-4xl font-semibold tracking-tighter">{size(history.reduce((sum, run) => sum + run.bytes, 0))}</span>
        <span className="text-soft">{t.history.total}</span>
      </p>
      <ul className="divide-y divide-line rounded-xl bg-card shadow-lift">
        {history.map(run => (
          <li key={run.id} className="flex min-h-16 items-center gap-4 px-4 py-3">
            <div className="min-w-0 flex-1">
              <p className="truncate font-medium">{run.techs.map(tech => t.techs[tech]).join(', ')}</p>
              <p className="text-xs text-soft">{[ago(run.days), t.history.by[run.by], t.items(run.count)].join(' · ')}</p>
            </div>
            {run.trash ? (
              <span className="flex items-center gap-2 text-xs text-soft">
                <span className={cn(run.bytes > 0 && '@max-2xl/page:hidden')}>{t.clean.inTrash(size(run.trash))}</span>
                <Button variant="secondary" size="sm" onClick={() => void core.openTrash()}>
                  {t.history.restore}
                </Button>
              </span>
            ) : null}
            <span aria-hidden="true" className="flex w-32 @max-2xl/page:hidden">
              <span style={{ width: `${run.bytes ? Math.max(2, (run.bytes / most) * 100) : 0}%` }} className="h-2 rounded-[3px] bg-freed" />
            </span>
            <span className="w-16 text-right font-medium tabular-nums">{run.bytes ? size(run.bytes) : null}</span>
          </li>
        ))}
      </ul>
    </Page>
  )
}
