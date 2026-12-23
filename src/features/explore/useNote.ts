import { useI18n } from '../../i18n/context'
import type { Note } from '../../model/types'

/** A note, in the app's language. */
export function useNote() {
  const { t, size } = useI18n()
  return (note: Note) => {
    switch (note.code) {
      case 'open':
        return t.notes.open(note.app)
      case 'database':
        return t.notes.database(note.engine)
      case 'apparent':
        return t.notes.apparent(size(note.bytes))
      case 'orphans':
        return t.notes.orphans(note.count)
      case 'running':
        return note.by ? t.notes.runningBy(note.by) : t.notes.running
      case 'building':
      case 'mobileFormats':
        return t.notes[note.code]
    }
  }
}
