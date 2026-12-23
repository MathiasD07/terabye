import { Switch as Base } from '@base-ui/react/switch'

type Props = { label: string; checked: boolean; onChange: (on: boolean) => void }

export const Switch = ({ label, checked, onChange }: Props) => (
  <Base.Root aria-label={label} checked={checked} onCheckedChange={onChange} className="flex h-5 w-8.5 shrink-0 rounded-full bg-half p-0.5 transition-colors data-checked:bg-act">
    <Base.Thumb className="size-4 rounded-full bg-white transition-transform data-checked:translate-x-3.5 dark:data-checked:bg-black" />
  </Base.Root>
)
