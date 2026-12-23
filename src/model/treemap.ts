export type Box = { x: number; y: number; w: number; h: number }

const sum = (values: readonly number[]) => values.reduce((a, b) => a + b, 0)

/** How stretched the worst rectangle of a row is: the closer to 1, the squarer. */
const worst = (row: readonly number[], side: number) => {
  const all = sum(row)
  return Math.max((side ** 2 * Math.max(...row)) / all ** 2, all ** 2 / (side ** 2 * Math.min(...row)))
}

/** Lays out rectangles as square as possible, with areas proportional to the values (largest to smallest). */
export function squarify(values: readonly number[], box: Box): Box[] {
  const all = sum(values)
  if (all <= 0 || box.w <= 0 || box.h <= 0) return []
  const areas = values.map(value => (value * box.w * box.h) / all)
  const placed: Box[] = []
  let rest = box
  let row: number[] = []

  const place = () => {
    const area = sum(row)
    const down = rest.w >= rest.h
    const thick = area / (down ? rest.h : rest.w)
    let at = down ? rest.y : rest.x
    for (const one of row) {
      const long = one / thick
      placed.push(down ? { x: rest.x, y: at, w: thick, h: long } : { x: at, y: rest.y, w: long, h: thick })
      at += long
    }
    rest = down ? { ...rest, x: rest.x + thick, w: rest.w - thick } : { ...rest, y: rest.y + thick, h: rest.h - thick }
    row = []
  }

  for (const area of areas) {
    const side = Math.min(rest.w, rest.h)
    if (row.length && worst([...row, area], side) > worst(row, side)) place()
    row.push(area)
  }
  if (row.length) place()
  return placed
}
