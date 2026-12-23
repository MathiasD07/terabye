import { Menu } from '@base-ui/react/menu'
import { CheckIcon, ChevronDownIcon } from 'lucide-react'

import { cn } from '../cn'
import { Button } from './button'

type Props<T extends string> = { label: string; value: T; start?: T; options: readonly (readonly [T, string])[]; className?: string; onChange: (value: T) => void }

/** A choice in a menu. By default it shows its name; away from its starting value, what is chosen. */
export function Pick<T extends string>({ label, value, start, options, className, onChange }: Props<T>) {
  const chosen = options.find(([key]) => key === value)?.[1]
  const changed = value !== start
  return (
    <Menu.Root>
      <Menu.Trigger render={<Button variant={changed && start !== undefined ? 'secondary' : 'ghost'} aria-label={`${label} : ${chosen}`} className={cn('px-2.5 font-normal', className)} />}>
        {changed ? chosen : label}
        <ChevronDownIcon className="size-3.5! opacity-60" />
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Positioner align="start" sideOffset={4} className="z-50">
          <Menu.Popup className="max-h-80 min-w-44 overflow-y-auto rounded-xl bg-card p-1 shadow-float transition duration-100 outline-none data-ending-style:opacity-0 data-starting-style:-translate-y-1 data-starting-style:opacity-0">
            <Menu.RadioGroup value={value} onValueChange={(next: T) => onChange(next)}>
              {options.map(([key, text]) => (
                <Menu.RadioItem key={key} value={key} closeOnClick className="flex h-8 cursor-pointer items-center gap-6 rounded-lg px-2.5 outline-none data-highlighted:bg-wash">
                  <span className="flex-1">{text}</span>
                  <Menu.RadioItemIndicator>
                    <CheckIcon className="size-4" />
                  </Menu.RadioItemIndicator>
                </Menu.RadioItem>
              ))}
            </Menu.RadioGroup>
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  )
}
