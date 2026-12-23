import { Menu } from '@base-ui/react/menu'
import { ChevronDownIcon, RotateCwIcon } from 'lucide-react'

import { useCore } from '../core/core'
import { ALL_FOUND, fakeCore } from '../fake/fakeCore'
import { useI18n } from '../i18n/context'
import { total } from '../model/find'
import { Button } from '../shared/ui/button'
import { Hint } from '../shared/ui/hint'
import { useSession } from './session'

/** The states to look at on fake data; not in the real app. */
function Stage() {
  const { t } = useI18n()
  const { welcome, scan, setItems } = useSession()
  const states = [
    [t.stage.welcome, welcome],
    [t.stage.scan, scan],
    [t.stage.empty, () => setItems([])],
    [t.stage.full, () => setItems(ALL_FOUND)],
  ] as const
  return (
    <Menu.Root>
      <Menu.Trigger render={<Button variant="ghost" size="sm" />}>
        {t.stage.label}
        <ChevronDownIcon />
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Positioner align="end" sideOffset={4} className="z-50">
          <Menu.Popup className="min-w-48 rounded-xl bg-card p-1 shadow-float outline-none">
            {states.map(([label, go]) => (
              <Menu.Item key={label} onClick={go} className="flex h-8 cursor-pointer items-center rounded-lg px-2.5 outline-none data-highlighted:bg-wash">
                {label}
              </Menu.Item>
            ))}
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  )
}

export function TopBar() {
  const { t, size } = useI18n()
  const { phase, items, scan } = useSession()
  const core = useCore()
  return (
    <header data-tauri-drag-region className="flex h-(--bar) shrink-0 items-center justify-end gap-1 px-2">
      {phase === 'scanning' ? (
        <span className="mr-2 flex items-center gap-2 text-xs text-soft tabular-nums">
          <RotateCwIcon className="size-3.5 animate-spin" />
          {t.scan.running} {size(total(items))}
        </span>
      ) : (
        <Hint side="bottom" text={t.scan.again}>
          <Button variant="ghost" size="icon-sm" aria-label={t.scan.again} onClick={scan}>
            <RotateCwIcon />
          </Button>
        </Hint>
      )}
      {import.meta.env.DEV && core === fakeCore ? <Stage /> : null}
    </header>
  )
}
