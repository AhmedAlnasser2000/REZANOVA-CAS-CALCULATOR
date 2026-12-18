// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** A fake browser for the offline app's unit and UI tests (OFFLINE1). */

import { vi } from 'vitest';
import type { OfflineAppHost } from './offline-app';

export const CHROME = 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36';
export const SAFARI_MAC = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15';
export const SAFARI_IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1';
export const CHROME_IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/140.0 Mobile/15E148 Safari/604.1';
export const FIREFOX = 'Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0';
export const SAMSUNG = 'Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/27.0 Chrome/125.0 Mobile Safari/537.36';

export class FakeWorker extends EventTarget {
  state = 'installed';
  readonly postMessage = vi.fn();
}

class FakeRegistration extends EventTarget {
  waiting: FakeWorker | null = null;
  installing: FakeWorker | null = null;
  readonly update = vi.fn(async () => undefined);
}

class FakeContainer extends EventTarget {
  controller: object | null = null;
  readonly registration = new FakeRegistration();
  readonly register = vi.fn(async () => this.registration);
}

export interface FakeOptions {
  userAgent?: string;
  standalone?: boolean;
  tauri?: boolean;
  serviceWorker?: boolean;
  persisted?: boolean;
}

export function fakeHost(options: FakeOptions = {}) {
  const win = new EventTarget() as EventTarget & {
    matchMedia: (query: string) => { matches: boolean };
    __TAURI_INTERNALS__?: unknown;
  };
  win.matchMedia = (query: string) => ({ matches: query === '(display-mode: standalone)' && options.standalone === true });
  if (options.tauri) win.__TAURI_INTERNALS__ = {};
  const container = new FakeContainer();
  const storage = {
    persisted: vi.fn(async () => options.persisted ?? false),
    persist: vi.fn(async () => true),
  };
  const doc = new EventTarget() as EventTarget & { visibilityState: DocumentVisibilityState };
  doc.visibilityState = 'visible';
  let clock = 0;
  const host = {
    window: win,
    navigator: {
      userAgent: options.userAgent ?? CHROME,
      serviceWorker: options.serviceWorker === false ? undefined : container,
      storage,
    },
    document: doc,
    reload: vi.fn(),
    now: () => clock,
  } as unknown as OfflineAppHost;
  return {
    host,
    win,
    container,
    storage,
    doc,
    advance(ms: number) {
      clock += ms;
    },
  };
}

export async function load(win: EventTarget) {
  win.dispatchEvent(new Event('load'));
  await vi.waitFor(() => undefined);
  await Promise.resolve();
  await Promise.resolve();
}
