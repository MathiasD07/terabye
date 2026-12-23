import { BracesIcon, CodeXmlIcon, CogIcon, ContainerIcon, HammerIcon, HexagonIcon, LaptopIcon, LayoutGridIcon, SmartphoneIcon, SparklesIcon, SquareTerminalIcon } from 'lucide-react'
import type { LucideIcon } from 'lucide-react'

import type { Tech } from '../../model/types'

export const TECH_ICON: Record<Tech, LucideIcon> = {
  rust: CogIcon,
  node: HexagonIcon,
  docker: ContainerIcon,
  xcode: HammerIcon,
  android: SmartphoneIcon,
  php: CodeXmlIcon,
  python: SquareTerminalIcon,
  ai: SparklesIcon,
  apps: LayoutGridIcon,
  macos: LaptopIcon,
  code: BracesIcon,
}
