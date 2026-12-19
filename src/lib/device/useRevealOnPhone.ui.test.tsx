// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { PHONE_MEDIA_QUERY } from './phone';
import { useRevealOnPhone } from './useRevealOnPhone';

// OFFLINE1 decision 20 (E): on a phone a run's result is brought into view once, when it first appears.
const originalMatchMedia = window.matchMedia;
function setPhone(phone: boolean) {
  window.matchMedia = ((query: string) => ({ matches: phone && query === PHONE_MEDIA_QUERY })) as unknown as typeof window.matchMedia;
}

function setup(top = 600) {
  const scrollIntoView = vi.fn();
  const element = { scrollIntoView, getBoundingClientRect: () => ({ top }) } as unknown as HTMLElement;
  const target = { current: element };
  const hook = renderHook((run: { running: boolean; shown: boolean }) => useRevealOnPhone(target, run), { initialProps: { running: false, shown: false } });
  return { scrollIntoView, rerender: hook.rerender };
}

describe('useRevealOnPhone', () => {
  afterEach(() => { window.matchMedia = originalMatchMedia; vi.useRealTimers(); });

  it('reveals the result once per run, when it first appears', () => {
    setPhone(true);
    vi.useFakeTimers();
    const { scrollIntoView, rerender } = setup();
    rerender({ running: true, shown: false });
    expect(scrollIntoView).not.toHaveBeenCalled();
    rerender({ running: true, shown: true });
    expect(scrollIntoView).toHaveBeenCalledTimes(1);
    expect(scrollIntoView).toHaveBeenLastCalledWith({ block: 'start', behavior: 'smooth' });
    // A long check: the reader has scrolled elsewhere (the result is far below), and is left alone when it ends.
    vi.advanceTimersByTime(5000);
    rerender({ running: false, shown: true });
    expect(scrollIntoView).toHaveBeenCalledTimes(1);
    // The next run reveals its own result.
    rerender({ running: true, shown: true });
    expect(scrollIntoView).toHaveBeenCalledTimes(2);
  });

  it('puts the result back when the run ends a moment after the reveal, or has slipped just above the top', () => {
    setPhone(true);
    vi.useFakeTimers();
    const quick = setup();
    quick.rerender({ running: true, shown: true });
    vi.advanceTimersByTime(100);
    quick.rerender({ running: false, shown: true });
    expect(quick.scrollIntoView).toHaveBeenCalledTimes(2);

    const slipped = setup(-36);
    slipped.rerender({ running: true, shown: true });
    vi.advanceTimersByTime(5000);
    slipped.rerender({ running: false, shown: true });
    expect(slipped.scrollIntoView).toHaveBeenCalledTimes(2);
  });

  it('reveals a result that arrives with the end of the run', () => {
    setPhone(true);
    const { scrollIntoView, rerender } = setup();
    rerender({ running: true, shown: false });
    rerender({ running: false, shown: true });
    expect(scrollIntoView).toHaveBeenCalledTimes(1);
  });

  it('does nothing on a desktop', () => {
    setPhone(false);
    const { scrollIntoView, rerender } = setup();
    rerender({ running: true, shown: true });
    rerender({ running: false, shown: true });
    expect(scrollIntoView).not.toHaveBeenCalled();
  });
});
