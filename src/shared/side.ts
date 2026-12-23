const KEY = 'terabye-side'

/** The right panel's width lives in a CSS variable: dragging it redraws no screen. */
export const setSide = (width: number | null) => {
  if (width) document.documentElement.style.setProperty('--side', `${width}px`)
  else document.documentElement.style.removeProperty('--side')
}

/** Keeps it for the next launch; `null` restores the original width. */
export const saveSide = (width: number | null) => {
  if (width) localStorage.setItem(KEY, String(width))
  else localStorage.removeItem(KEY)
  setSide(width)
}

export const restoreSide = () => setSide(Number(localStorage.getItem(KEY)) || null)
