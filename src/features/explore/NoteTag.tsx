import type { Item, Note } from '../../model/types'
import { cn } from '../../shared/cn'
import { useNote } from './useNote'

/** What needs an action or may cost a lot is in color; the rest is a detail. */
const LOUD: ReadonlySet<Note['code']> = new Set(['building', 'open', 'database', 'running'])

/** In a row, only the note that matters most. */
export function NoteTag({ item }: { item: Item }) {
  const say = useNote()
  const note = item.notes.find(one => LOUD.has(one.code)) ?? item.notes.find(one => one.code !== 'mobileFormats')
  return note ? <span className={cn('truncate text-xs', LOUD.has(note.code) ? 'text-warn' : 'text-soft')}>{say(note)}</span> : null
}
