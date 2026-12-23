import { useCallback, useState } from 'react'

/** A choice kept on the Mac; an unknown value goes back to the default. */
export function usePref<T extends string>(key: string, values: readonly T[], start: T): [T, (value: T) => void] {
  const [value, setValue] = useState<T>(() => values.find(known => known === localStorage.getItem(key)) ?? start)
  const save = useCallback(
    (next: T) => {
      localStorage.setItem(key, next)
      setValue(next)
    },
    [key],
  )
  return [value, save]
}
