// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest'
import { ACTIVE_CAPABILITIES } from '../virtual-keyboard/capabilities'
import {
  clampGuideIndex,
  getGuideListEntries,
  getGuideParentRoute,
  getGuideRouteMeta,
  moveGuideIndex,
} from './navigation'

describe('guide navigation', () => {
  it('returns route metadata for home and article flows', () => {
    expect(getGuideRouteMeta({ screen: 'home' }, ACTIVE_CAPABILITIES).breadcrumb).toEqual([
      'Guide',
      'Home',
    ])

    expect(
      getGuideRouteMeta(
        { screen: 'article', articleId: 'algebra-new-equation' },
        ACTIVE_CAPABILITIES,
      ).breadcrumb,
    ).toEqual(['Guide', 'Algebra', 'New Equation'])
  })

  it('derives list entries for the Algebra domain and the home page', () => {
    const algebraEntries = getGuideListEntries(
      { screen: 'domain', domainId: 'algebra' },
      ACTIVE_CAPABILITIES,
    )
    const homeEntries = getGuideListEntries({ screen: 'home' }, ACTIVE_CAPABILITIES)

    expect(algebraEntries.map((entry) => entry.id)).toEqual(['algebra-new-equation'])
    expect(homeEntries.map((entry) => entry.route)).toEqual([
      { screen: 'domain', domainId: 'algebra' },
      { screen: 'symbolLookup', query: '' },
    ])
  })

  it('supports one-level back behavior', () => {
    expect(getGuideParentRoute({ screen: 'home' })).toBeNull()
    expect(getGuideParentRoute({ screen: 'symbolLookup', query: '' })).toEqual({ screen: 'home' })
    expect(
      getGuideParentRoute({ screen: 'article', articleId: 'algebra-new-equation' }),
    ).toEqual({
      screen: 'domain',
      domainId: 'algebra',
    })
  })

  it('clamps and moves guide selection indices', () => {
    expect(clampGuideIndex(-4, 6)).toBe(0)
    expect(clampGuideIndex(99, 6)).toBe(5)
    expect(moveGuideIndex(0, -1, 6)).toBe(0)
    expect(moveGuideIndex(2, 2, 6)).toBe(4)
  })
})
