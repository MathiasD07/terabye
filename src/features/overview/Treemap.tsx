import { motion } from 'motion/react'
import { useLayoutEffect, useMemo, useRef, useState } from 'react'
import { useNavigate } from 'react-router'

import { useI18n } from '../../i18n/context'
import { total } from '../../model/find'
import { squarify } from '../../model/treemap'
import type { Box } from '../../model/treemap'
import { TECHS } from '../../model/types'
import type { Item, Tech } from '../../model/types'
import { cn } from '../../shared/cn'
import { SOFT } from '../../shared/motion'
import { FILL } from '../../shared/ui/fill'
import { Hint } from '../../shared/ui/hint'

const GAP = 14
const HEAD = 24

type Tile = { key: string; item?: Item; more: number; box: Box }
type Block = { tech: Tech; bytes: number; box: Box; tiles: Tile[] }

const inset = ({ x, y, w, h }: Box, by: number): Box => ({ x: x + by, y: y + by, w: Math.max(0, w - by * 2), h: Math.max(0, h - by * 2) })

/** A technology: its name, then its items; the crumbs are gathered in a last square. */
function blockOf(tech: Tech, items: Item[], outer: Box): Block {
  const box = inset(outer, GAP / 2)
  const head = box.h > 56 && box.w > 40 ? HEAD : 0
  const inner = { ...box, y: box.y + head, h: box.h - head }
  const bytes = total(items)
  const big = items.filter(item => (item.bytes / bytes) * inner.w * inner.h > 380)
  const crumbs = items.filter(item => !big.includes(item))
  const boxes = squarify([...big.map(item => item.bytes), ...(crumbs.length ? [total(crumbs)] : [])], inner)
  const tiles = boxes.map((one, at): Tile => ({ key: big[at]?.id ?? `${tech}-crumbs`, item: big[at], more: big[at] ? 0 : crumbs.length, box: inset(one, 1) }))
  return { tech, bytes, box, tiles }
}

function layout(items: readonly Item[], w: number, h: number): Block[] {
  const groups = TECHS.map(tech => items.filter(item => item.tech === tech).toSorted((a, b) => b.bytes - a.bytes))
    .filter(group => group.length)
    .toSorted((a, b) => total(b) - total(a))
  const boxes = squarify(
    groups.map(group => total(group)),
    { x: -GAP / 2, y: -GAP / 2, w: w + GAP, h: h + GAP },
  )
  return groups.flatMap((group, at) => {
    const [box, first] = [boxes[at], group[0]]
    return box && first ? [blockOf(first.tech, group, box)] : []
  })
}

function TileButton({ tile, tech }: { tile: Tile; tech: Tech }) {
  const { t, size } = useI18n()
  const go = useNavigate()
  const { item, box, more } = tile
  const roomy = box.w > 78 && box.h > 54
  const label = item ? [item.name, t.kinds[item.kind].name, size(item.bytes), t.levels[item.level]].join(' · ') : t.overview.others(more)
  return (
    <Hint text={label}>
      <motion.button
        type="button"
        aria-label={label}
        initial={{ opacity: 0, scale: 0.9, x: box.x, y: box.y, width: box.w, height: box.h }}
        animate={{ opacity: 1, scale: 1, x: box.x, y: box.y, width: box.w, height: box.h }}
        exit={{ opacity: 0, scale: 0.6 }}
        transition={SOFT}
        onClick={() => void go(item ? `/find/${tech}?item=${encodeURIComponent(item.id)}` : `/find/${tech}`)}
        className={cn(
          'absolute top-0 left-0 flex flex-col overflow-hidden rounded-md text-left text-xs leading-snug transition-[filter] duration-150 hover:brightness-94 dark:hover:brightness-112',
          item ? FILL[item.level] : 'bg-ink/12',
          item?.level === 'safe' && 'text-on-freed',
          roomy && 'p-2.5',
        )}
      >
        {roomy && item ? (
          <>
            <span className="max-w-full truncate font-medium">{item.name}</span>
            {box.h > 72 ? <span className="max-w-full truncate opacity-75">{t.kinds[item.kind].name}</span> : null}
            <span className="tabular-nums opacity-75">{size(item.bytes)}</span>
          </>
        ) : null}
      </motion.button>
    </Hint>
  )
}

/** Everything that can be freed, to scale: twice the area is twice the space. */
export function Treemap({ items }: { items: readonly Item[] }) {
  const { t, size } = useI18n()
  const go = useNavigate()
  const frame = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState({ w: 0, h: 0 })
  useLayoutEffect(() => {
    if (!frame.current) return
    const watch = new ResizeObserver(([entry]) => {
      if (entry) setRoom({ w: entry.contentRect.width, h: entry.contentRect.height })
    })
    watch.observe(frame.current)
    return () => watch.disconnect()
  }, [])
  const blocks = useMemo(() => layout(items, room.w, room.h), [items, room])
  return (
    <div ref={frame} className="relative min-h-0 flex-1">
      {blocks.map(({ tech, bytes, box, tiles }) => (
        <section key={tech} aria-label={t.techs[tech]}>
          {box.h > 56 && box.w > 40 ? (
            <motion.button
              type="button"
              initial={{ opacity: 0, x: box.x, y: box.y }}
              animate={{ opacity: 1, x: box.x, y: box.y }}
              transition={SOFT}
              style={{ width: box.w, height: HEAD }}
              onClick={() => void go(`/find/${tech}`)}
              className="absolute top-0 left-0 flex items-start gap-1.5 overflow-hidden px-px text-left text-xs whitespace-nowrap hover:underline"
            >
              <span className="truncate font-medium">{t.techs[tech]}</span>
              {box.w > 110 ? <span className="text-soft tabular-nums">{size(bytes)}</span> : null}
            </motion.button>
          ) : null}
          {tiles.map(tile => (
            <TileButton key={tile.key} tile={tile} tech={tech} />
          ))}
        </section>
      ))}
    </div>
  )
}
