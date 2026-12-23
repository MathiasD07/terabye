import { Button as Base } from '@base-ui/react/button'
import { cva } from 'class-variance-authority'
import type { VariantProps } from 'class-variance-authority'
import { LoaderCircleIcon } from 'lucide-react'

import { cn } from '../cn'

const look = cva('inline-flex shrink-0 items-center justify-center gap-1.5 rounded-lg font-medium whitespace-nowrap transition-colors data-disabled:opacity-40 [&_svg]:size-4', {
  variants: {
    variant: {
      primary: 'bg-act text-act-ink hover:bg-act/85',
      secondary: 'bg-wash text-ink hover:bg-ink/10',
      ghost: 'text-soft hover:bg-wash hover:text-ink data-popup-open:bg-wash data-popup-open:text-ink',
      danger: 'bg-danger text-white hover:bg-danger/90 dark:text-black',
    },
    size: { md: 'h-8 px-3', sm: 'h-7 px-2.5 text-xs [&_svg]:size-3.5', lg: 'h-10 rounded-xl px-4', icon: 'size-8', 'icon-sm': 'size-7' },
  },
  defaultVariants: { variant: 'primary', size: 'md' },
})

type Props = Omit<Base.Props, 'className'> & VariantProps<typeof look> & { className?: string; loading?: boolean }

export const Button = ({ className, variant, size, loading = false, disabled, children, ...props }: Props) => (
  <Base className={cn(look({ variant, size }), className)} disabled={loading ? true : disabled} {...props}>
    {loading ? <LoaderCircleIcon className="animate-spin" /> : null}
    {children}
  </Base>
)
