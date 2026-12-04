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
      hook.result.current.openGuideRoute({ screen: 'domain', domainId: 'calculus' });
    });
    act(() => {
      hook.result.current.setCurrentGuideSelectionIndex(1);
    });

    expect(hook.result.current.guideSelection.domain.calculus).toBe(1);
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

  it('selects article examples and exposes the selected Guide example', () => {
    const { hook } = renderGuideRuntime();

    act(() => {
      hook.result.current.openGuideRoute({ screen: 'article', articleId: 'calculus-derivatives' });
    });

    expect(hook.result.current.guideArticle?.id).toBe('calculus-derivatives');
    expect(hook.result.current.selectedGuideExample).toBeDefined();
    const firstExample = hook.result.current.selectedGuideExample;

    act(() => {
      hook.result.current.setCurrentGuideSelectionIndex(1);
    });

    expect(hook.result.current.currentGuideSelectionIndex).toBe(1);
    expect(hook.result.current.selectedGuideExample).toBeDefined();
    expect(hook.result.current.selectedGuideExample).not.toBe(firstExample);
  });
});
