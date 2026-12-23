import { Checkbox } from '@base-ui/react/checkbox'
import { CheckIcon, MinusIcon } from 'lucide-react'

import { cn } from '../cn'

type Props = { label: string; checked: boolean; mixed?: boolean; disabled?: boolean; className?: string; onChange: (on: boolean) => void }

export const Check = ({ label, checked, mixed = false, disabled = false, className, onChange }: Props) => (
  <Checkbox.Root
    aria-label={label}
    checked={checked}
    indeterminate={mixed}
    disabled={disabled}
    onCheckedChange={onChange}
    className={cn(
      'flex size-4 shrink-0 items-center justify-center rounded-[5px] bg-card shadow-[inset_0_0_0_1.5px_var(--half)] transition-colors hover:shadow-[inset_0_0_0_1.5px_var(--ink)] data-checked:bg-act data-checked:shadow-none data-disabled:opacity-35 data-disabled:hover:shadow-[inset_0_0_0_1.5px_var(--half)] data-indeterminate:bg-act data-indeterminate:shadow-none',
      className,
    )}
  >
    <Checkbox.Indicator className="text-act-ink [&_svg]:size-3 [&_svg]:stroke-3">{mixed ? <MinusIcon /> : <CheckIcon />}</Checkbox.Indicator>
  </Checkbox.Root>
)
