// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  CHROME,
  CHROME_IPHONE,
  FIREFOX,
  FakeWorker,
  SAFARI_IPHONE,
  SAFARI_MAC,
  SAMSUNG,
  fakeHost,
  load,
} from './offline-app.test-support';
import {
  activateUpdate,
  getOfflineAppState,
  installStepsKind,
  promptInstall,
  resetOfflineAppForTests,
  startOfflineApp,
} from './offline-app';
import { isAppleMobile, isSafari, keepIosFromZoomingIntoFields, safariMajorVersion } from '../device/apple';

afterEach(() => resetOfflineAppForTests());

describe('browser detection', () => {
  it('treats only Safari as Safari', () => {
    expect(isSafari(SAFARI_MAC)).toBe(true);
    expect(isSafari(SAFARI_IPHONE)).toBe(true);
    expect(isSafari(CHROME)).toBe(false);
    expect(isSafari(CHROME_IPHONE)).toBe(false);
    expect(isSafari(FIREFOX)).toBe(false);
    expect(isSafari(SAMSUNG)).toBe(false);
  });

  it('reads Safari\'s major version', () => {
    expect(safariMajorVersion(SAFARI_MAC)).toBe(18);
    expect(safariMajorVersion(CHROME)).toBeNull();
  });

  it('knows iPhones and iPads, including iPadOS reporting itself as a Mac', () => {
    expect(isAppleMobile({ userAgent: SAFARI_IPHONE })).toBe(true);
    expect(isAppleMobile({ userAgent: SAFARI_MAC, platform: 'MacIntel', maxTouchPoints: 5 })).toBe(true);
    expect(isAppleMobile({ userAgent: SAFARI_MAC, platform: 'MacIntel', maxTouchPoints: 0 })).toBe(false);
  });
});

describe('iOS field zoom', () => {
  function viewportDoc(content: string) {
    const attributes = new Map([['name', 'viewport'], ['content', content]]);
    const meta = {
      getAttribute: (name: string) => attributes.get(name) ?? null,
      setAttribute: (name: string, value: string) => void attributes.set(name, value),
    };
    return { meta, doc: { querySelector: () => meta } as unknown as Pick<Document, 'querySelector'> };
  }

  it('caps the scale on iPhone and iPad only, once', () => {
    const { meta, doc } = viewportDoc('width=device-width, initial-scale=1.0');
    keepIosFromZoomingIntoFields(doc, { userAgent: SAFARI_IPHONE });
    keepIosFromZoomingIntoFields(doc, { userAgent: SAFARI_IPHONE });
    expect(meta.getAttribute('content')).toBe('width=device-width, initial-scale=1.0, maximum-scale=1');
  });

  it('leaves Android and desktop pinch zoom alone', () => {
    const { meta, doc } = viewportDoc('width=device-width, initial-scale=1.0');
    keepIosFromZoomingIntoFields(doc, { userAgent: SAMSUNG });
    keepIosFromZoomingIntoFields(doc, { userAgent: SAFARI_MAC, platform: 'MacIntel', maxTouchPoints: 0 });
    expect(meta.getAttribute('content')).toBe('width=device-width, initial-scale=1.0');
  });
});

describe('startOfflineApp', () => {
  it('does nothing inside the Tauri desktop app', async () => {
    const fake = fakeHost({ tauri: true });
    startOfflineApp(fake.host);
    await load(fake.win);
    expect(getOfflineAppState().supported).toBe(false);
    expect(fake.container.register).not.toHaveBeenCalled();
  });

  it('does nothing where the browser has no service workers', async () => {
    const fake = fakeHost({ serviceWorker: false });
    startOfflineApp(fake.host);
    await load(fake.win);
    expect(getOfflineAppState().supported).toBe(false);
  });

  it('registers /sw.js only after the page has loaded, bypassing the HTTP cache for the worker script', async () => {
    const fake = fakeHost();
    startOfflineApp(fake.host);
    expect(getOfflineAppState().supported).toBe(true);
    expect(fake.container.register).not.toHaveBeenCalled();
    await load(fake.win);
    expect(fake.container.register).toHaveBeenCalledWith('/sw.js', { scope: '/', updateViaCache: 'none' });
  });

  it('becomes ready offline when a worker takes control', async () => {
    const fake = fakeHost();
    startOfflineApp(fake.host);
    await load(fake.win);
    expect(getOfflineAppState().offlineReady).toBe(false);
    fake.container.controller = {};
    fake.container.dispatchEvent(new Event('controllerchange'));
    expect(getOfflineAppState().offlineReady).toBe(true);
  });
});

describe('install', () => {
  it('offers the browser prompt once beforeinstallprompt arrives, and only then', async () => {
    const fake = fakeHost();
    startOfflineApp(fake.host);
    expect(getOfflineAppState().install).toBeNull();
    const event = Object.assign(new Event('beforeinstallprompt', { cancelable: true }), {
      prompt: vi.fn(async () => undefined),
      userChoice: Promise.resolve({ outcome: 'accepted' as const }),
    });
    fake.win.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(getOfflineAppState().install).toBe('prompt');
    await promptInstall();
    expect(event.prompt).toHaveBeenCalledTimes(1);
    expect(getOfflineAppState().install).toBeNull();
  });

  it('offers Safari its own steps, choosing the Share sheet on an iPhone', () => {
    const fake = fakeHost({ userAgent: SAFARI_IPHONE });
    startOfflineApp(fake.host);
    expect(getOfflineAppState().install).toBe('safari-steps');
    expect(installStepsKind()).toBe('apple-mobile');
  });

  it('offers no steps on a Mac whose Safari predates Add to Dock (Safari 17)', () => {
    startOfflineApp(fakeHost({ userAgent: SAFARI_MAC.replace('Version/18.0', 'Version/16.6') }).host);
    expect(getOfflineAppState().install).toBeNull();
  });

  it('offers nothing when already installed, and asks once to keep data', async () => {
    const fake = fakeHost({ userAgent: SAFARI_IPHONE, standalone: true });
    startOfflineApp(fake.host);
    expect(getOfflineAppState()).toMatchObject({ installed: true, install: null });
    await vi.waitFor(() => expect(fake.storage.persist).toHaveBeenCalledTimes(1));
  });

  it('never asks to keep data in a normal browser tab', async () => {
    const fake = fakeHost();
    startOfflineApp(fake.host);
    await load(fake.win);
    expect(fake.storage.persist).not.toHaveBeenCalled();
  });

  it('asks to keep data right after the app is installed', async () => {
    let standalone = false;
    const fake = fakeHost();
    fake.win.matchMedia = () => ({ matches: standalone });
    startOfflineApp(fake.host);
    standalone = true;
    fake.win.dispatchEvent(new Event('appinstalled'));
    expect(getOfflineAppState()).toMatchObject({ installed: true, install: null });
    await vi.waitFor(() => expect(fake.storage.persist).toHaveBeenCalledTimes(1));
  });
});

describe('updates', () => {
  it('a first install is not an update', async () => {
    const fake = fakeHost();
    fake.container.registration.waiting = new FakeWorker();
    startOfflineApp(fake.host);
    await load(fake.win);
    expect(getOfflineAppState().updateReady).toBe(false);
  });

  it('shows the notice when a new version waits, and reloads only after Reload is clicked', async () => {
    const fake = fakeHost();
    fake.container.controller = {};
    startOfflineApp(fake.host);
    await load(fake.win);
    expect(getOfflineAppState().updateReady).toBe(false);

    const next = new FakeWorker();
    fake.container.registration.installing = next;
    fake.container.registration.dispatchEvent(new Event('updatefound'));
    fake.container.registration.waiting = next;
    next.dispatchEvent(new Event('statechange'));
    expect(getOfflineAppState().updateReady).toBe(true);

    // The old worker giving way on its own (another tab's Reload) does not reload this page.
    fake.container.dispatchEvent(new Event('controllerchange'));
    expect(fake.host.reload).not.toHaveBeenCalled();

    activateUpdate();
    expect(next.postMessage).toHaveBeenCalledWith({ type: 'rezanova:activate' });
    expect(fake.host.reload).not.toHaveBeenCalled();
    fake.container.dispatchEvent(new Event('controllerchange'));
    expect(fake.host.reload).toHaveBeenCalledTimes(1);
    fake.container.dispatchEvent(new Event('controllerchange'));
    expect(fake.host.reload).toHaveBeenCalledTimes(1);
  });

  it('checks for a new version when the page is shown again, at most once an hour', async () => {
    const fake = fakeHost();
    startOfflineApp(fake.host);
    await load(fake.win);
    const update = fake.container.registration.update;
    fake.doc.dispatchEvent(new Event('visibilitychange'));
    expect(update).not.toHaveBeenCalled();
    fake.advance(60 * 60 * 1000);
    fake.doc.dispatchEvent(new Event('visibilitychange'));
    expect(update).toHaveBeenCalledTimes(1);
    fake.advance(10 * 60 * 1000);
    fake.doc.dispatchEvent(new Event('visibilitychange'));
    expect(update).toHaveBeenCalledTimes(1);
  });
});
