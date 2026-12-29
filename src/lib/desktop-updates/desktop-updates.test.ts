// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  cancelDownload, checkAtStart, checkNow, getDesktopUpdateState, hideBar, RELEASES_URL, resetDesktopUpdatesForTests, update,
  type DesktopUpdateHost, type UpdateCheck,
} from './desktop-updates';

const newer: UpdateCheck = { current: '0.4.0', available: '0.5.0', installsItself: true };

function fakeHost(patch: Partial<DesktopUpdateHost> = {}) {
  const host = {
    check: vi.fn(async () => newer), install: vi.fn(async () => undefined), cancel: vi.fn(async () => undefined),
    restart: vi.fn(async () => undefined), openPage: vi.fn(async () => undefined), ...patch,
  };
  resetDesktopUpdatesForTests(host);
  return host;
}
const failing = (reason: unknown) => vi.fn(async () => { throw reason; });

beforeEach(() => resetDesktopUpdatesForTests());

describe('the check at the start', () => {
  it('offers a newer version and downloads nothing', async () => {
    const host = fakeHost();
    await checkAtStart('');
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'available', version: '0.5.0', current: '0.4.0', bar: true });
    expect(host.install).not.toHaveBeenCalled();
  });

  it('says nothing about a skipped version, and offers the one after it', async () => {
    fakeHost();
    await checkAtStart('0.5.0');
    expect(getDesktopUpdateState().bar).toBe(false);
    fakeHost({ check: async () => ({ ...newer, available: '0.5.1' }) });
    await checkAtStart('0.5.0');
    expect(getDesktopUpdateState()).toMatchObject({ version: '0.5.1', bar: true });
  });

  it('is silent when there is nothing newer and when there is no connection', async () => {
    fakeHost({ check: async () => ({ ...newer, available: null }) });
    await checkAtStart('');
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'newest', bar: false });
    fakeHost({ check: failing('unreachable') });
    await checkAtStart('');
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'idle', failure: null, bar: false });
  });
});

describe('the check asked for in Settings', () => {
  it('offers a skipped version again', async () => {
    fakeHost();
    await checkAtStart('0.5.0');
    await checkNow();
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'available', bar: true });
  });

  it('says why it failed, and an unknown reason is not shown as it came', async () => {
    fakeHost({ check: failing('unreachable') });
    await checkNow();
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'check-failed', failure: 'unreachable' });
    fakeHost({ check: failing(new Error('<b>odd</b>')) });
    await checkNow();
    expect(getDesktopUpdateState().failure).toBe('unreadable');
  });
});

describe('Update', () => {
  it('downloads, counts, installs and waits for a restart that a new check does not undo', async () => {
    const percents: number[] = [];
    const host = fakeHost({ install: async onPercent => { onPercent(40); percents.push(getDesktopUpdateState().percent); } });
    await checkAtStart('');
    await update();
    expect(percents).toEqual([40]);
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'installed', version: '0.5.0', bar: true });
    await checkNow();
    expect(host.check).toHaveBeenCalledTimes(1);
    expect(host.restart).not.toHaveBeenCalled();
  });

  it('opens the download page where the package cannot replace itself', async () => {
    const host = fakeHost({ check: async () => ({ ...newer, installsItself: false }) });
    await checkAtStart('');
    await update();
    expect(host.openPage).toHaveBeenCalledWith(RELEASES_URL);
    expect(host.install).not.toHaveBeenCalled();
  });

  it('goes back to the offer when it is cancelled', async () => {
    let stop: (reason: unknown) => void = () => undefined;
    fakeHost({ install: () => new Promise((_, reject) => { stop = reject; }), cancel: async () => stop('cancelled') });
    await checkAtStart('');
    const running = update();
    expect(getDesktopUpdateState().phase).toBe('downloading');
    await cancelDownload();
    await running;
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'available', bar: true });
  });

  it('keeps the reason when it fails, and can be tried again', async () => {
    const install = vi.fn<DesktopUpdateHost['install']>().mockRejectedValueOnce('untrusted').mockResolvedValueOnce();
    fakeHost({ install });
    await checkAtStart('');
    await update();
    expect(getDesktopUpdateState()).toMatchObject({ phase: 'install-failed', failure: 'untrusted', bar: true });
    await update();
    expect(getDesktopUpdateState().phase).toBe('installed');
  });

  it('does nothing before a version was offered', async () => {
    const host = fakeHost();
    await update();
    expect(host.install).not.toHaveBeenCalled();
    expect(host.openPage).not.toHaveBeenCalled();
  });
});

it('Later hides the bar and a check by hand brings it back', async () => {
  fakeHost();
  await checkAtStart('');
  hideBar();
  expect(getDesktopUpdateState().bar).toBe(false);
  await checkNow();
  expect(getDesktopUpdateState().bar).toBe(true);
});
