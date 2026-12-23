import { describe, expect, it } from 'vitest'

import { squarify } from './treemap'

describe('squarify', () => {
  const box = { x: 10, y: 20, w: 600, h: 400 }

  it('gives each value a proportional area', () => {
    const values = [60, 30, 20, 10]
    const areas = squarify(values, box).map(({ w, h }) => w * h)
    for (const [at, value] of values.entries()) expect(areas[at]).toBeCloseTo((value / 120) * 600 * 400, 3)
  })

  it('stays within the frame', () => {
    for (const { x, y, w, h } of squarify([50, 20, 9, 8, 7, 3, 2, 1], box)) {
      expect(x).toBeGreaterThanOrEqual(9.999)
      expect(y).toBeGreaterThanOrEqual(19.999)
      expect(x + w).toBeLessThanOrEqual(610.001)
      expect(y + h).toBeLessThanOrEqual(420.001)
    }
  })

  it('draws nothing without a value or room', () => {
    expect(squarify([], box)).toEqual([])
    expect(squarify([1], { ...box, w: 0 })).toEqual([])
  })
})
