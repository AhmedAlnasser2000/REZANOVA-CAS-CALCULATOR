// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest'
import { ACTIVE_CAPABILITIES } from '../virtual-keyboard/capabilities'
import { searchGuide } from './search'

describe('guide search', () => {
  it('finds New Equation\'s teaching vocabulary', () => {
    for (const term of ['inequalities', 'quantifier', 'assumption', 'cylindrical']) {
      expect(searchGuide(term, ACTIVE_CAPABILITIES).some((result) => result.id === 'algebra-new-equation'), term).toBe(true)
    }
  })

  it('finds the 3D controls by the words people bring from other apps', () => {
    for (const [term, section] of [['key binding', 'change'], ['rotate', 'mouse'], ['gizmo', 'corner'], ['shortcut', 'keys'], ['WASD', 'walk']]) {
      expect(searchGuide(term, ACTIVE_CAPABILITIES).find((result) => result.id === 'graph-3d-controls')?.route, term)
        .toEqual({ screen: 'article', articleId: 'graph-3d-controls', section })
    }
  })

  it('finds no removed workspace articles', () => {
    expect(searchGuide('Maclaurin', ACTIVE_CAPABILITIES).some((result) => result.kind === 'article')).toBe(false)
    expect(searchGuide('phase shift', ACTIVE_CAPABILITIES).some((result) => result.kind === 'article')).toBe(false)
  })

  it('distinguishes sigma from the summation operator', () => {
    const results = searchGuide('sigma', ACTIVE_CAPABILITIES)

    expect(results.some((result) => result.title.includes('Σ') || result.description.toLowerCase().includes('sigma'))).toBe(true)
  })

  it('connects integral notation to the supported workspace', () => {
    const integral = searchGuide('integral', ACTIVE_CAPABILITIES).find((result) => result.kind === 'symbol')

    expect(integral?.route).toEqual({screen:'article',articleId:'integrate'})
  })
})
