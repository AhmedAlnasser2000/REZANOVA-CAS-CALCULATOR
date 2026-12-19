// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, renderHook } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { createKeyboardContext } from '../../lib/virtual-keyboard/capabilities';
import { useGuideRuntime } from './useGuideRuntime';

function renderGuideRuntime() {
  const enabledCapabilities = createKeyboardContext('calculate').enabledCapabilities;
  const hook = renderHook(() => useGuideRuntime({ enabledCapabilities }));
  return { hook };
}

describe('useGuideRuntime', () => {
  it('persists Guide selection independently by route type', () => {
    const { hook } = renderGuideRuntime();

    act(() => {
      hook.result.current.setCurrentGuideSelectionIndex(2);
    });

    expect(hook.result.current.guideSelection.home).toBe(2);
    expect(hook.result.current.currentGuideSelectionIndex).toBe(2);

    act(() => {
      hook.result.current.openGuideRoute({ screen: 'domain', domainId: 'algebra' });
    });
    act(() => {
      hook.result.current.setCurrentGuideSelectionIndex(1);
    });

    expect(hook.result.current.guideSelection.domain.algebra).toBe(1);
    expect(hook.result.current.currentGuideSelectionIndex).toBe(1);

    act(() => {
      hook.result.current.openGuideRoute({ screen: 'home' });
    });

    expect(hook.result.current.currentGuideSelectionIndex).toBe(2);
  });

  it('updates Guide search and symbol lookup query routes', () => {
    const { hook } = renderGuideRuntime();

    act(() => {
      hook.result.current.openGuideRoute({ screen: 'search', query: '' });
    });
    act(() => {
      hook.result.current.setGuideQuery('integral');
    });

    expect(hook.result.current.guideRoute).toEqual({ screen: 'search', query: 'integral' });
    expect(hook.result.current.guideSearchQuery).toBe('integral');

    act(() => {
      hook.result.current.openGuideRoute({ screen: 'symbolLookup', query: '' });
    });
    act(() => {
      hook.result.current.setGuideQuery('pi');
    });

    expect(hook.result.current.guideRoute).toEqual({ screen: 'symbolLookup', query: 'pi' });
    expect(hook.result.current.guideSearchQuery).toBe('pi');
  });

  it('opens an article and keeps its own selection', () => {
    const { hook } = renderGuideRuntime();

    act(() => {
      hook.result.current.openGuideRoute({ screen: 'article', articleId: 'algebra-new-equation' });
    });

    expect(hook.result.current.guideArticle?.id).toBe('algebra-new-equation');
    expect(hook.result.current.selectedGuideExample?.id).toBe('quadratic');

    act(() => {
      hook.result.current.setCurrentGuideSelectionIndex(1);
    });

    expect(hook.result.current.guideSelection.article['algebra-new-equation']).toBe(1);
  });
});

it('remembers bookmarks and section offsets, keeps search history in session and resets only Guide', () => {
  localStorage.clear();
  localStorage.setItem('unrelated', 'safe');
  const first = renderGuideRuntime().hook;
  act(() => first.result.current.openGuideRoute({screen:'search', query:'solve'}));
  act(() => first.result.current.reader.record(124));
  act(() => first.result.current.openGuideRoute({screen:'article', articleId:'parameters'}));
  act(() => {
    first.result.current.reader.record(412,{articleId:'parameters', section:'cases', offset:12});
    first.result.current.reader.toggleBookmark('parameters');
    first.result.current.reader.back();
  });
  expect(first.result.current.guideSearchQuery).toBe('solve');
  expect(first.result.current.reader.scroll.current).toBe(124);
  first.unmount();
  const second = renderGuideRuntime().hook;
  expect(second.result.current.reader.visit).toEqual({route:{screen:'article', articleId:'parameters', section:'cases'},scroll:12});
  expect(second.result.current.reader.bookmarks).toEqual(['parameters']);
  act(() => second.result.current.reader.reset());
  expect(second.result.current.guideRoute.screen).toBe('home');
  expect(second.result.current.reader.bookmarks).toEqual([]);
  expect(localStorage.getItem('unrelated')).toBe('safe');
  localStorage.clear();
});
