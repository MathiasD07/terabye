import { useSession } from '../../app/session'
import { EVERY } from '../../core/core'
import type { Rule } from '../../core/core'
import { useI18n } from '../../i18n/context'
import { isLocked, total } from '../../model/find'
import { cn } from '../../shared/cn'
import { Page } from '../../shared/ui/page'
import { Pick } from '../../shared/ui/pick'
import { Switch } from '../../shared/ui/switch'

const OVER = ['0', '5', '10', '20'] as const

function RuleRow({ rule }: { rule: Rule }) {
  const { t, size, ago } = useI18n()
  const { items, setRule } = useSession()
  const now = total(items.filter(item => item.rule === rule.name && !isLocked(item)))
  const over = OVER.find(one => Number(one) === rule.over) ?? '0'
  return (
    <li className="flex min-h-16 flex-wrap items-center gap-x-4 gap-y-1 px-4 py-3">
      <Switch label={t.auto.rules[rule.name]} checked={rule.on} onChange={on => setRule({ ...rule, on })} />
      <div className="min-w-60 flex-1">
        <p className="font-medium">{t.auto.rules[rule.name]}</p>
        <p className="text-xs text-soft">{[t.auto.now(size(now)), rule.last ? t.auto.last(size(rule.last.bytes), ago(rule.last.days)) : null].filter(Boolean).join(' · ')}</p>
      </div>
      <div className={cn('flex gap-1 transition-opacity', !rule.on && 'opacity-45')}>
        <Pick label={t.auto.when} value={rule.every} onChange={every => setRule({ ...rule, every })} options={EVERY.map(every => [every, t.auto.every[every]] as const)} />
        <Pick
          label={t.auto.threshold}
          value={over}
          onChange={next => setRule({ ...rule, over: Number(next) })}
          options={OVER.map(one => [one, one === '0' ? t.auto.always : t.auto.over(one)] as const)}
        />
      </div>
    </li>
  )
}

export function AutoPage() {
  const { t } = useI18n()
  const { rules, refused } = useSession()
  return (
    <Page title={t.nav.auto}>
      <ul className="divide-y divide-line rounded-xl bg-card shadow-lift">
        {rules.map(rule => (
          <RuleRow key={rule.name} rule={rule} />
        ))}
      </ul>
      {refused ? <p className="mt-3 px-4 text-warn">{refused === 'moved' ? t.auto.moved : t.auto.refused(refused)}</p> : null}
    </Page>
  )
}
