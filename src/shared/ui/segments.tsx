import { Radio } from '@base-ui/react/radio'
import { RadioGroup } from '@base-ui/react/radio-group'
import type { ReactNode } from 'react'

type Props<T extends string> = { label: string; value: T; options: readonly (readonly [T, ReactNode])[]; onChange: (value: T) => void }

/** A few short choices, all visible. */
export const Segments = <T extends string>({ label, value, options, onChange }: Props<T>) => (
  <RadioGroup aria-label={label} value={value} onValueChange={(next: T) => onChange(next)} className="flex shrink-0 rounded-lg bg-wash p-0.5">
    {options.map(([key, text]) => (
      <Radio.Root
        key={key}
        value={key}
        className="flex h-7 items-center gap-1.5 rounded-md px-2.5 whitespace-nowrap text-soft transition-colors hover:text-ink data-checked:bg-card data-checked:font-medium data-checked:text-ink data-checked:shadow-lift dark:data-checked:bg-ink/14"
      >
        {text}
      </Radio.Root>
    ))}
  </RadioGroup>
)
