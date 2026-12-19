// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { WorkspaceTabs } from '../WorkspaceTabs';
import { OfflineUpdateNotice } from './OfflineUpdateNotice';
import { OfflineStatusPanel } from '../settings/OfflineStatusPanel';
import { resetOfflineAppForTests, startOfflineApp } from '../../../lib/pwa/offline-app';
import { FakeWorker, SAFARI_IPHONE, SAFARI_MAC, fakeHost, load } from '../../../lib/pwa/offline-app.test-support';
import '../../../styles/app/shell.css';
import '../../../styles/app/offline.css';

function renderTabs() {
  render(
    <WorkspaceTabs
      tabs={[]}
      onCloseOtherTabs={vi.fn()}
      onCloseTab={vi.fn()}
      onCreateBlankTab={vi.fn()}
      onCreateGraphPageTab={vi.fn()}
      onCreateNotebookPageTab={vi.fn()}
      onFocusTab={vi.fn()}
      onOpenAppPageTab={vi.fn()}
      onRenameTab={vi.fn()}
      onStopJobsInTab={vi.fn()}
    />,
  );
}

function openMenu() {
  fireEvent.click(screen.getByTestId('workspace-tab-add-menu'));
}

afterEach(() => {
  resetOfflineAppForTests();
  delete (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
});

describe('Menu → Install as app', () => {
  it('is absent where the browser offers no install (development, Tauri, Firefox, or already installed)', () => {
    renderTabs();
    openMenu();
    expect(screen.queryByRole('menuitem', { name: 'Install as app' })).not.toBeInTheDocument();
  });

  it("shows the browser's install prompt", async () => {
    const fake = fakeHost();
    startOfflineApp(fake.host);
    const prompt = vi.fn(async () => undefined);
    act(() => {
      fake.win.dispatchEvent(
        Object.assign(new Event('beforeinstallprompt', { cancelable: true }), {
          prompt,
          userChoice: Promise.resolve({ outcome: 'dismissed' as const }),
        }),
      );
    });
    renderTabs();
    openMenu();
    await act(async () => {
      fireEvent.click(screen.getByRole('menuitem', { name: 'Install as app' }));
    });
    expect(prompt).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId('workspace-tab-create-menu')).not.toBeInTheDocument();
  });

  it("opens Safari's steps on a Mac, and Escape closes them with focus back on the Menu button", () => {
    startOfflineApp(fakeHost({ userAgent: SAFARI_MAC }).host);
    renderTabs();
    openMenu();
    fireEvent.click(screen.getByRole('menuitem', { name: 'Install as app' }));
    const dialog = screen.getByRole('dialog', { name: 'Install REZANOVA as an app' });
    expect(dialog).toHaveTextContent("In Safari's File menu, choose Add to Dock.");
    expect(screen.getByRole('button', { name: 'Close' })).toHaveFocus();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(screen.getByTestId('workspace-tab-add-menu')).toHaveFocus();
  });

  it("shows the Share sheet steps on an iPhone", () => {
    startOfflineApp(fakeHost({ userAgent: SAFARI_IPHONE }).host);
    renderTabs();
    openMenu();
    fireEvent.click(screen.getByRole('menuitem', { name: 'Install as app' }));
    expect(screen.getByRole('dialog')).toHaveTextContent('Tap the Share button, then Add to Home Screen.');
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
});

describe('update notice', () => {
  it('appears when a new version waits, and Reload hands over to it', async () => {
    const fake = fakeHost();
    fake.container.controller = {};
    fake.container.registration.waiting = new FakeWorker();
    startOfflineApp(fake.host);
    render(<OfflineUpdateNotice />);
    expect(screen.queryByTestId('offline-update-notice')).not.toBeInTheDocument();
    await act(async () => load(fake.win));
    expect(screen.getByTestId('offline-update-notice')).toHaveTextContent('A new version of REZANOVA is ready.');
    expect(fake.host.reload).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole('button', { name: 'Reload' }));
    expect(fake.container.registration.waiting.postMessage).toHaveBeenCalledWith({ type: 'rezanova:activate' });
    act(() => {
      fake.container.dispatchEvent(new Event('controllerchange'));
    });
    expect(fake.host.reload).toHaveBeenCalledTimes(1);
  });
});

describe('Settings → Offline', () => {
  it('says the desktop app is always offline', () => {
    (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = {};
    render(<OfflineStatusPanel />);
    expect(screen.getByTestId('offline-status-ready')).toHaveTextContent('The desktop app always works offline.');
    expect(screen.queryByTestId('offline-status-data')).not.toBeInTheDocument();
  });

  it('says when the browser cannot keep the app', () => {
    render(<OfflineStatusPanel />);
    expect(screen.getByTestId('offline-status-ready')).toHaveTextContent('This browser cannot keep the app');
  });

  it('shows readiness, the cached version and whether data is protected', async () => {
    const fake = fakeHost({ persisted: true });
    startOfflineApp(fake.host);
    render(<OfflineStatusPanel />);
    expect(screen.getByTestId('offline-status-ready')).toHaveTextContent('Not ready offline yet');
    const port = vi.fn((message: unknown, transfer: MessagePort[]) => {
      if ((message as { type: string }).type === 'rezanova:version') transfer[0].postMessage({ version: 'a1b2c3d4e5f60718' });
    });
    fake.container.controller = { postMessage: port };
    await act(async () => {
      fake.container.dispatchEvent(new Event('controllerchange'));
    });
    expect(screen.getByTestId('offline-status-ready')).toHaveTextContent('Ready offline');
    expect(await screen.findByText('Version a1b2c3d4e5f60718')).toBeInTheDocument();
    expect(screen.getByTestId('offline-status-data')).toHaveTextContent('Your data is protected');
  });
});
