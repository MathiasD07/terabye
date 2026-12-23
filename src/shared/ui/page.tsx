import type { ReactNode } from 'react'

type Props = { title: string; children: ReactNode }

/** A reading page: a title, then its centered content. */
export const Page = ({ title, children }: Props) => (
  <div className="min-h-0 flex-1 overflow-y-auto">
    <div className="mx-auto max-w-4xl px-8 pt-7 pb-16">
      <h1 className="mb-6 text-2xl font-semibold tracking-tight">{title}</h1>
      {children}
    </div>
  </div>
)
