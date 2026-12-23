import { useCallback, useEffect, useMemo, useState } from 'react'
import type { ReactNode } from 'react'

import { useCore } from '../core/core'
import type { Found, Rule, Run } from '../core/core'
import { after, withoutApp } from '../features/clean/plan'
import type { Steps } from '../features/clean/plan'
import { useI18n } from '../i18n/context'
import { isLocked } from '../model/find'
import type { Disk, Item, Project } from '../model/types'
import { usePref } from '../shared/usePref'
import { PRECIOUS, SessionContext } from './session'
import type { Phase } from './session'

/** What every screen shares: the scan, the current choices and the open cleanup. */
export function SessionProvider({ start, children }: { start: Phase; children: ReactNode }) {
  const core = useCore()
  const { lang } = useI18n()
  // A new object per scan: starting one during another really starts from zero.
  const [stage, setStage] = useState<{ phase: Phase }>({ phase: start })
  const { phase } = stage
  const [found, setFound] = useState<Item[]>([])
  const [precious, setPrecious] = usePref('terabye-precious', PRECIOUS, 'trash')
  const [disk, setDisk] = useState<Disk>({ total: 0, free: 0 })
  const [projects, setProjects] = useState<Project[]>([])
  const [history, setHistory] = useState<Run[]>([])
  const [rules, setRules] = useState<Rule[]>([])
  const [refused, setRefused] = useState<string | null>(null)
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set())
  const [review, setReview] = useState<Item[] | null>(null)

  // With the "Permanent" setting, every screen announces a deletion without the Trash.
  const items = useMemo(() => (precious === 'trash' ? found : found.map((item): Item => (item.removal === 'trash' ? { ...item, removal: 'delete' } : item))), [found, precious])

  const refresh = useCallback(() => {
    void core.disk().then(setDisk)
    void core.history().then(setHistory)
    void core.rules().then(setRules)
  }, [core])

  // The Trash is emptied in Finder: back in the window, the numbers are read again.
  useEffect(() => {
    refresh()
    window.addEventListener('focus', refresh)
    return () => window.removeEventListener('focus', refresh)
  }, [refresh])

  useEffect(() => void core.saveLanguage(lang), [core, lang])

  // A click on a notification shows what was just cleaned.
  useEffect(() => {
    core.onNotice(() => {
      refresh()
      location.hash = '#/history'
    })
  }, [core, refresh])

  const scan = useCallback(() => {
    setFound([])
    setSelected(new Set())
    refresh()
    setStage({ phase: 'scanning' })
  }, [refresh])

  // Leaving the scan, or starting another, stops the previous one.
  useEffect(() => {
    if (stage.phase !== 'scanning') return
    const control = new AbortController()
    const keep = (batch: Found) => {
      if ('projects' in batch) setProjects(batch.projects)
      else setFound(before => [...before, ...batch.items])
    }
    const search = async () => {
      await core.scan(keep, control.signal)
      if (!control.signal.aborted) setStage({ phase: 'ready' })
    }
    void search()
    return () => control.abort()
  }, [core, stage])

  const toggle = useCallback((list: readonly Item[], on: boolean) => {
    setSelected(before => {
      const next = new Set(before)
      for (const item of list)
        if (on && !isLocked(item)) next.add(item.id)
        else next.delete(item.id)
      return next
    })
  }, [])

  const finish = useCallback(
    (steps: Steps) => {
      setFound(before => after(before, steps))
      setSelected(before => new Set([...before].filter(id => !steps.has(id))))
      refresh()
    },
    [refresh],
  )

  // The rule changes right away on screen; a refusal puts it back.
  const setRule = useCallback(
    async (rule: Rule) => {
      setRules(before => before.map(one => (one.name === rule.name ? rule : one)))
      const why = await core.saveRule(rule).then(
        () => null,
        (error: unknown) => (error instanceof Error ? error.message : String(error)),
      )
      setRefused(why)
      if (why) setRules(await core.rules())
    },
    [core],
  )

  const value = useMemo(
    () => ({
      phase,
      items,
      disk,
      projects,
      history,
      rules,
      selected,
      review,
      precious,
      setPrecious,
      scan,
      welcome: () => {
        setFound([])
        setStage({ phase: 'welcome' })
      },
      setItems: (next: Item[]) => {
        setFound(next)
        setSelected(new Set())
        setStage({ phase: 'ready' })
      },
      setRule: (rule: Rule) => void setRule(rule),
      refused,
      toggle,
      clear: () => setSelected(new Set()),
      open: (list: readonly Item[]) => setReview(list.filter(item => !isLocked(item))),
      close: () => setReview(null),
      closed: (app: string) => setFound(before => withoutApp(before, app)),
      finish,
    }),
    [phase, items, disk, projects, history, rules, refused, setRule, selected, review, precious, setPrecious, scan, toggle, finish],
  )
  return <SessionContext value={value}>{children}</SessionContext>
}
