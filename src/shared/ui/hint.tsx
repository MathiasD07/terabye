import { Tooltip } from '@base-ui/react/tooltip'
import type { ReactElement, ReactNode } from 'react'

type Props = { text: ReactNode; side?: 'top' | 'right' | 'bottom'; children: ReactElement }

export const Hint = ({ text, side = 'top', children }: Props) => (
  <Tooltip.Root>
    <Tooltip.Trigger render={children} />
    <Tooltip.Portal>
      <Tooltip.Positioner side={side} sideOffset={6} className="z-60">
        <Tooltip.Popup className="max-w-72 rounded-lg bg-act px-2.5 py-1.5 text-xs text-act-ink transition-opacity duration-100 data-ending-style:opacity-0 data-starting-style:opacity-0">
          {text}
        </Tooltip.Popup>
      </Tooltip.Positioner>
    </Tooltip.Portal>
  </Tooltip.Root>
)
