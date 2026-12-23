import { FolderIcon, PlusIcon, XIcon } from 'lucide-react'
import { useEffect, useState } from 'react'
import type { ReactNode } from 'react'

import { MODES, useColorMode } from '../../app/colorMode'
import { PRECIOUS, useSession } from '../../app/session'
import { useUpdate } from '../../app/update'
import { useAccess } from '../../app/useAccess'
import { useCore } from '../../core/core'
import { LANGUAGES, useI18n } from '../../i18n/context'
import { Button } from '../../shared/ui/button'
import { Page } from '../../shared/ui/page'
import { Segments } from '../../shared/ui/segments'
import { Switch } from '../../shared/ui/switch'

const Row = ({ label, children }: { label: string; children: ReactNode }) => (
  <div className="flex min-h-14 flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3">
    <span className="font-medium">{label}</span>
    {children}
  </div>
)

export function SettingsPage() {
  const { t, choice, choose } = useI18n()
  const [mode, setMode] = useColorMode()
  const { precious, setPrecious } = useSession()
  const [ignored, setIgnored] = useState<string[]>([])
  const { given, asked, ask } = useAccess()
  const { version, looks, setLooks } = useUpdate()
  const core = useCore()
  useEffect(() => {
    void core.ignored().then(setIgnored)
  }, [core])
  const ignore = (folders: string[]) => {
    void core.saveIgnored(folders)
    setIgnored(folders)
  }
  const add = async () => {
    const folder = await core.pickFolder()
    if (folder) ignore([...new Set([...ignored, folder])])
  }
  const text = t.settings
  return (
    <Page title={t.nav.settings}>
      <div className="grid gap-5">
        <div className="divide-y divide-line rounded-xl bg-card shadow-lift">
          <Row label={text.language}>
            <Segments label={text.language} value={choice} onChange={choose} options={LANGUAGES.map(one => [one, text.languages[one]] as const)} />
          </Row>
          <Row label={text.theme}>
            <Segments label={text.theme} value={mode} onChange={setMode} options={MODES.map(one => [one, text.themes[one]] as const)} />
          </Row>
        </div>
        <div className="divide-y divide-line rounded-xl bg-card shadow-lift">
          <Row label={text.access}>
            {given ? (
              <span className="text-soft">{text.accessGiven}</span>
            ) : (
              <Button variant="secondary" onClick={asked ? () => void core.reopen() : ask}>
                {asked ? t.welcome.reopen : text.accessOpen}
              </Button>
            )}
          </Row>
          <Row label={text.precious}>
            <Segments label={text.precious} value={precious} onChange={setPrecious} options={PRECIOUS.map(one => [one, text.preciousModes[one]] as const)} />
          </Row>
        </div>
        <section className="rounded-xl bg-card shadow-lift">
          <Row label={text.ignored}>
            <Button variant="secondary" onClick={() => void add()}>
              <PlusIcon />
              {text.add}
            </Button>
          </Row>
          <ul className="px-2 not-empty:pb-2">
            {ignored.map(folder => (
              <li key={folder} className="group flex h-9 items-center gap-2.5 rounded-lg px-2 hover:bg-wash">
                <FolderIcon className="size-4 text-soft" />
                <span className="flex-1 truncate font-mono text-xs">{folder}</span>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label={`${text.remove} ${folder}`}
                  className="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
                  onClick={() => ignore(ignored.filter(one => one !== folder))}
                >
                  <XIcon />
                </Button>
              </li>
            ))}
          </ul>
        </section>
        <div className="divide-y divide-line rounded-xl bg-card shadow-lift">
          <Row label={text.looks}>
            <Switch label={text.looks} checked={looks} onChange={setLooks} />
          </Row>
          <Row label={text.version}>
            <span className="text-soft tabular-nums">{version}</span>
          </Row>
        </div>
      </div>
    </Page>
  )
}
