// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { saveWhenDesktopCloses } from './desktop-close';
import { onHandOver } from './pending-work';

const desktop = vi.hoisted(() => ({ ask: null as null | (() => void), invoke: vi.fn(async () => undefined) }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async (name: string, asked: () => void) => { if (name === 'save-before-close') desktop.ask = asked; } }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: desktop.invoke }));

beforeEach(async () => { vi.useFakeTimers(); desktop.invoke.mockClear(); await saveWhenDesktopCloses(); });
afterEach(() => vi.useRealTimers());

it('answers only when a page has saved and the stored tabs had time to reach the disk', async () => {
  let saved: () => void = () => undefined;
  const stop = onHandOver(() => new Promise<void>((resolve) => { saved = resolve; }));
  desktop.ask?.();
  await vi.advanceTimersByTimeAsync(1_000);
  expect(desktop.invoke).not.toHaveBeenCalled();
  saved();
  await vi.advanceTimersByTimeAsync(1);
  expect(desktop.invoke).toHaveBeenCalledWith('saved_before_close');
  stop();
});

it('gives the stored tabs their time also when no page holds anything back', async () => {
  desktop.ask?.();
  await vi.advanceTimersByTimeAsync(700);
  expect(desktop.invoke).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(100);
  expect(desktop.invoke).toHaveBeenCalledTimes(1);
});

it('does not wait for ever, and a save that fails does not keep the app open', async () => {
  const stops = [onHandOver(() => new Promise(() => undefined)), onHandOver(() => Promise.reject(new Error('disk full')))];
  desktop.ask?.();
  await vi.advanceTimersByTimeAsync(2_600);
  expect(desktop.invoke).toHaveBeenCalledTimes(1);
  for (const stop of stops) stop();
});
