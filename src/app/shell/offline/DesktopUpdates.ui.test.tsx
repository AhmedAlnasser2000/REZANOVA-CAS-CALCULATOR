// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { resetDesktopUpdatesForTests, type DesktopUpdateHost, type UpdateCheck } from '../../../lib/desktop-updates/desktop-updates';
import { DEFAULT_SETTINGS, type Settings } from '../../../types/calculator';
import { onHandOver } from '../../runtime/pending-work';
import { SettingsPage } from '../SettingsPage';
import { DesktopUpdateNotice } from './DesktopUpdateNotice';

const newer: UpdateCheck = { current: '0.4.0', available: '0.5.0', installsItself: true };
const desktop = window as { __TAURI_INTERNALS__?: unknown };

function fakeHost(patch: Partial<DesktopUpdateHost> = {}) {
  const host = {
    check: vi.fn(async () => newer), install: vi.fn(async () => undefined), cancel: vi.fn(async () => undefined),
    restart: vi.fn(async () => undefined), openPage: vi.fn(async () => undefined), ...patch,
  };
  resetDesktopUpdatesForTests(host);
  return host;
}

async function showBar(settings: Settings | null = DEFAULT_SETTINGS) {
  const onPatch = vi.fn();
  const view = await act(async () => render(<DesktopUpdateNotice settings={settings} onPatch={onPatch} />));
  return { onPatch, ...view };
}
const press = (name: string) => act(async () => { fireEvent.click(screen.getByRole('button', { name })); });
const bar = () => screen.queryByTestId('desktop-update-notice');

beforeEach(() => { desktop.__TAURI_INTERNALS__ = {}; });
afterEach(() => { delete desktop.__TAURI_INTERNALS__; resetDesktopUpdatesForTests(); });

describe('the update bar', () => {
  it('waits for the settings, asks once, and never in the web app', async () => {
    const host = fakeHost();
    const { rerender } = await showBar(null);
    expect(host.check).not.toHaveBeenCalled();
    for (let time = 0; time < 2; time += 1) {
      await act(async () => rerender(<DesktopUpdateNotice settings={{ ...DEFAULT_SETTINGS }} onPatch={vi.fn()} />));
    }
    expect(host.check).toHaveBeenCalledTimes(1);

    delete desktop.__TAURI_INTERNALS__;
    const web = fakeHost();
    await showBar();
    expect(web.check).not.toHaveBeenCalled();
  });

  it('asks nothing when the switch is off, also when it is turned on later', async () => {
    const host = fakeHost();
    const { rerender } = await showBar({ ...DEFAULT_SETTINGS, checkForUpdates: false });
    await act(async () => rerender(<DesktopUpdateNotice settings={DEFAULT_SETTINGS} onPatch={vi.fn()} />));
    expect(host.check).not.toHaveBeenCalled();
  });

  it('names both versions and offers four ways', async () => {
    fakeHost();
    await showBar();
    expect(bar()).toHaveTextContent('REZANOVA 0.5.0 is available. You have 0.4.0.');
    expect(screen.getAllByRole('button').map(button => button.textContent)).toEqual(['Update', "What's new", 'Skip this version', 'Later']);
  });

  it('Skip this version remembers it, Later only hides the bar', async () => {
    fakeHost();
    const { onPatch } = await showBar();
    await press('Later');
    expect(bar()).toBeNull();
    expect(onPatch).not.toHaveBeenCalled();

    fakeHost();
    const next = await showBar();
    await press('Skip this version');
    expect(next.onPatch).toHaveBeenCalledWith({ skippedUpdate: '0.5.0' });
    expect(bar()).toBeNull();
  });

  it('shows the download with Cancel', async () => {
    let tell: (percent: number) => void = () => undefined;
    const host = fakeHost({ install: onPercent => { tell = onPercent; return new Promise(() => undefined); } });
    await showBar();
    await press('Update');
    act(() => tell(40));
    expect(screen.getByRole('progressbar', { name: 'Downloading REZANOVA 0.5.0' })).toHaveValue(40);
    await press('Cancel');
    expect(host.cancel).toHaveBeenCalled();
  });

  it('saves what a page still holds back before it restarts', async () => {
    const steps: string[] = [];
    fakeHost({ restart: async () => { steps.push('restart'); } });
    const stop = onHandOver(() => steps.push('saved'));
    await showBar();
    await press('Update');
    expect(bar()).toHaveTextContent('REZANOVA 0.5.0 is installed. It opens at the next start.');
    await press('Restart now');
    expect(steps).toEqual(['saved']);
    await vi.waitFor(() => expect(steps).toEqual(['saved', 'restart']), { timeout: 2_000 });
    stop();
  });

  it('says that a file without the right signature was not installed', async () => {
    const host = fakeHost({ install: async () => { throw 'untrusted'; } });
    await showBar();
    await press('Update');
    expect(bar()).toHaveTextContent('does not carry the right signature, so it was not installed');
    await press('Open the download page');
    expect(host.openPage).toHaveBeenCalled();
  });

  it('names the download page where the package cannot replace itself', async () => {
    const host = fakeHost({ check: async () => ({ ...newer, installsItself: false }) });
    await showBar();
    expect(screen.queryByRole('button', { name: 'Update' })).toBeNull();
    await press('Open the download page');
    expect(host.openPage).toHaveBeenCalled();
    expect(host.install).not.toHaveBeenCalled();
  });
});

describe('Settings → General → Updates', () => {
  const settingsPage = (onPatch = vi.fn()) => render(
    <SettingsPage settings={DEFAULT_SETTINGS} onPatch={onPatch} onClearHistory={vi.fn()} onResetCalculatorMemory={vi.fn()} />,
  );

  it('is in the desktop app only', () => {
    delete desktop.__TAURI_INTERNALS__;
    settingsPage();
    expect(screen.queryByTestId('settings-desktop-updates')).toBeNull();
  });

  it('turns the check at the start off', () => {
    const onPatch = vi.fn();
    settingsPage(onPatch);
    fireEvent.click(screen.getByRole('switch', { name: 'Check for updates when REZANOVA starts' }));
    expect(onPatch).toHaveBeenCalledWith({ checkForUpdates: false });
  });

  it('checks by hand and says how it went', async () => {
    fakeHost({ check: async () => ({ ...newer, available: null }) });
    settingsPage();
    await press('Check for updates now');
    expect(screen.getByTestId('settings-desktop-updates')).toHaveTextContent('REZANOVA 0.4.0 is the newest version.');
  });
});
