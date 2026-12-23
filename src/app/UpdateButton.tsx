import { DownloadIcon } from 'lucide-react'

import { useI18n } from '../i18n/context'
import { Button } from '../shared/ui/button'
import { Hint } from '../shared/ui/hint'
import { useUpdate } from './update'

/** A new version is out: one click installs it and reopens the app. */
export function UpdateButton({ wide }: { wide: boolean }) {
  const { t } = useI18n()
  const { newer, installing, failed, install } = useUpdate()
  if (!newer) return null
  const label = installing ? t.update.running : t.update.get(newer.version)
  const reasons: Record<string, string> = { moved: t.auto.moved, busy: t.update.busy }
  const why = failed ? (reasons[failed] ?? t.update.failed(failed)) : null
  const button = (
    <Button size={wide ? 'md' : 'icon'} loading={installing} aria-label={label} onClick={install} className={wide ? 'w-full' : undefined}>
      {installing ? null : <DownloadIcon />}
      {wide ? label : null}
    </Button>
  )
  return (
    <div className="mb-1 grid gap-1.5">
      {wide ? (
        button
      ) : (
        <Hint side="right" text={why ?? label}>
          {button}
        </Hint>
      )}
      {wide && why ? <p className="px-1 text-xs text-pretty text-warn">{why}</p> : null}
    </div>
  )
}
