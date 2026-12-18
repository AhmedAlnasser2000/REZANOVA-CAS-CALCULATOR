// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The offline web app's page side (OFFLINE1, docs/architecture/app-shell/offline1-spec.md §4): registers the service
 * worker (`dist/sw.js`, written by tools/build-service-worker.mjs), and keeps three states the shell shows:
 * - whether the app can be installed, and how ("Install as app" in the Menu, or Safari's own steps);
 * - whether an update is ready ("Update ready — Reload"); the page reloads only when that notice is clicked;
 * - whether the app is ready offline.
 * Nothing here runs in development or inside the Tauri desktop app. The browser is passed in, so tests use fakes.
 */

/** What "Install as app" does here: the browser's own prompt, Safari's steps, or nothing (unavailable or installed). */
export type InstallAction = 'prompt' | 'safari-steps' | null;

export interface OfflineAppState {
  /** The service worker runs here (a production web build outside Tauri, in a browser that has service workers). */
  readonly supported: boolean;
  readonly install: InstallAction;
  /** The app runs installed (its own window or home-screen icon). */
  readonly installed: boolean;
  /** A new version is cached and waits for the page to reload. */
  readonly updateReady: boolean;
  /** A service worker controls this page, so its files come from the cache. */
  readonly offlineReady: boolean;
}

/** The deferred `beforeinstallprompt` event (Chromium browsers). */
interface InstallPromptEvent extends Event {
  prompt(): Promise<void>;
  readonly userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>;
}

/** The parts of the browser this module uses. */
export interface OfflineAppHost {
  readonly window: Pick<Window, 'addEventListener' | 'matchMedia'> & { readonly __TAURI_INTERNALS__?: unknown };
  readonly navigator: {
    readonly userAgent: string;
    readonly platform?: string;
    readonly maxTouchPoints?: number;
    readonly standalone?: boolean;
    readonly serviceWorker?: ServiceWorkerContainer;
    readonly storage?: Pick<StorageManager, 'persist' | 'persisted'>;
  };
  readonly document: Pick<Document, 'addEventListener' | 'visibilityState'>;
  readonly reload: () => void;
  readonly now: () => number;
}

const INITIAL: OfflineAppState = { supported: false, install: null, installed: false, updateReady: false, offlineReady: false };
/** How often a long-open page asks for a new version, at most, when it becomes visible again. */
const UPDATE_CHECK_INTERVAL_MS = 60 * 60 * 1000;

let state: OfflineAppState = INITIAL;
let host: OfflineAppHost | null = null;
let registration: ServiceWorkerRegistration | null = null;
let deferredPrompt: InstallPromptEvent | null = null;
const listeners = new Set<() => void>();

function set(patch: Partial<OfflineAppState>) {
  const next = { ...state, ...patch };
  if (Object.keys(next).every(key => next[key as keyof OfflineAppState] === state[key as keyof OfflineAppState])) return;
  state = next;
  for (const listener of listeners) listener();
}

/** The Tauri desktop app (it is offline already and has no service worker). */
export function isTauriHost(target: OfflineAppHost['window']): boolean {
  return '__TAURI_INTERNALS__' in target;
}

/** Running installed: a standalone window, or a home-screen app on iOS. */
export function isStandalone(target: OfflineAppHost): boolean {
  return target.window.matchMedia('(display-mode: standalone)').matches || target.navigator.standalone === true;
}

/** Safari (macOS or iOS), which has no install prompt: its users add the app from Safari's own menus. */
export function isSafari(userAgent: string): boolean {
  return /Safari\//u.test(userAgent) && !/(Chrome|Chromium|CriOS|FxiOS|EdgiOS|Edg|OPR|SamsungBrowser|Android)\//u.test(userAgent);
}

/** iPhone or iPad (iPadOS reports itself as a Mac with touch). */
export function isAppleMobile(target: OfflineAppHost['navigator']): boolean {
  return /iPhone|iPad|iPod/u.test(target.userAgent) || (target.platform === 'MacIntel' && (target.maxTouchPoints ?? 0) > 1);
}

function installAction(target: OfflineAppHost): InstallAction {
  if (isStandalone(target)) return null;
  if (deferredPrompt) return 'prompt';
  return isSafari(target.navigator.userAgent) ? 'safari-steps' : null;
}

/** Asks the browser to keep the app's data, once, and only when the app runs installed (decision 7). */
async function keepDataWhenInstalled(target: OfflineAppHost) {
  const storage = target.navigator.storage;
  if (!storage || !isStandalone(target)) return;
  try {
    if (!(await storage.persisted())) await storage.persist();
  } catch {
    // The browser decides; the Settings row shows what it decided.
  }
}

function watchForUpdates(target: OfflineAppHost, reg: ServiceWorkerRegistration, container: ServiceWorkerContainer) {
  // A worker waiting while this page is controlled is a new version; the very first install is not an update.
  const check = () => set({ updateReady: Boolean(reg.waiting && container.controller) });
  check();
  reg.addEventListener('updatefound', () => {
    const installing = reg.installing;
    installing?.addEventListener('statechange', () => {
      if (installing.state === 'installed') check();
    });
  });
  let lastCheck = target.now();
  target.document.addEventListener('visibilitychange', () => {
    if (target.document.visibilityState !== 'visible' || target.now() - lastCheck < UPDATE_CHECK_INTERVAL_MS) return;
    lastCheck = target.now();
    void reg.update().catch(() => undefined);
  });
}

/**
 * Starts the offline app: install-state listeners at once, the service worker after the page has loaded. Call once,
 * from the production entry. Does nothing inside Tauri or where the browser has no service workers.
 */
export function startOfflineApp(target: OfflineAppHost): void {
  host = target;
  const container = target.navigator.serviceWorker;
  if (isTauriHost(target.window) || !container) return;
  set({ supported: true, installed: isStandalone(target), install: installAction(target) });
  target.window.addEventListener('beforeinstallprompt', event => {
    event.preventDefault();
    deferredPrompt = event as InstallPromptEvent;
    set({ install: installAction(target) });
  });
  target.window.addEventListener('appinstalled', () => {
    deferredPrompt = null;
    set({ install: null, installed: true });
    void keepDataWhenInstalled(target);
  });
  container.addEventListener('controllerchange', () => set({ offlineReady: Boolean(container.controller) }));
  void keepDataWhenInstalled(target);
  const register = async () => {
    try {
      registration = await container.register('/sw.js', { scope: '/', updateViaCache: 'none' });
      set({ offlineReady: Boolean(container.controller) });
      watchForUpdates(target, registration, container);
    } catch {
      // No offline support this time (private mode, storage refused): the app still runs online.
    }
  };
  target.window.addEventListener('load', () => void register());
}

/** Shows the browser's install prompt (Menu → Install as app). */
export async function promptInstall(): Promise<void> {
  const event = deferredPrompt;
  if (!event) return;
  deferredPrompt = null;
  await event.prompt();
  await event.userChoice.catch(() => undefined);
  if (host) set({ install: installAction(host) });
}

/**
 * The update notice's Reload: the waiting version takes over, and this page reloads once it does. Only this click
 * reloads a page; other open pages keep running until they are reloaded or closed.
 */
export function activateUpdate(): void {
  const waiting = registration?.waiting;
  const container = host?.navigator.serviceWorker;
  if (!waiting || !container || !host) return;
  const reload = host.reload;
  container.addEventListener('controllerchange', () => reload(), { once: true });
  waiting.postMessage({ type: 'rezanova:activate' });
}

/** The version the controlling service worker serves, or null (no worker, or no answer within a second). */
export function cachedVersion(): Promise<string | null> {
  const controller = host?.navigator.serviceWorker?.controller;
  if (!controller) return Promise.resolve(null);
  return new Promise(resolve => {
    const channel = new MessageChannel();
    const timer = setTimeout(() => resolve(null), 1000);
    channel.port1.onmessage = event => {
      clearTimeout(timer);
      const version = (event.data as { version?: unknown } | null)?.version;
      resolve(typeof version === 'string' ? version : null);
    };
    controller.postMessage({ type: 'rezanova:version' }, [channel.port2]);
  });
}

/** Which Safari steps the install dialog shows: the Share sheet (iPhone, iPad) or the File menu (Mac). */
export function installStepsKind(): 'apple-mobile' | 'mac' {
  return host && isAppleMobile(host.navigator) ? 'apple-mobile' : 'mac';
}

/** Whether the browser keeps this app's data when disk space runs low, or null where it cannot say. */
export async function dataProtected(): Promise<boolean | null> {
  const storage = host?.navigator.storage;
  if (!storage) return null;
  try {
    return await storage.persisted();
  } catch {
    return null;
  }
}

export function subscribeOfflineApp(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function getOfflineAppState(): OfflineAppState {
  return state;
}

/** The browser host, for the production entry. */
export function browserOfflineAppHost(): OfflineAppHost {
  return {
    window,
    navigator: navigator as OfflineAppHost['navigator'],
    document,
    reload: () => window.location.reload(),
    now: () => Date.now(),
  };
}

/** Test-only: forgets every state and listener. */
export function resetOfflineAppForTests(): void {
  state = INITIAL;
  host = null;
  registration = null;
  deferredPrompt = null;
  listeners.clear();
}
