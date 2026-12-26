// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * Optional updates of the desktop app (RELEASE4, docs/architecture/app-shell/release4-updater-spec.md). The Rust side
 * (src-tauri/src/updates) asks for the newest version, checks the signature and replaces the app; this keeps what the
 * bar and Settings show. Nothing is downloaded before the Update button is pressed. The web app updates in another way
 * (src/lib/pwa/offline-app.ts). The desktop app is passed in, so tests use a fake.
 */

/** The page's releases list on GitHub: "What's new", and the download page of the packages that cannot update themselves. */
export const RELEASES_URL = 'https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/releases';

export type UpdateCheck = { readonly current: string; readonly available: string | null; readonly installsItself: boolean };
export type UpdateFailure = 'unreachable' | 'unreadable' | 'untrusted' | 'not-writable' | 'cancelled' | 'not-ready';

export type DesktopUpdateState = {
  readonly phase: 'idle' | 'checking' | 'check-failed' | 'newest' | 'available' | 'downloading' | 'install-failed' | 'installed';
  /** The version that runs, once a check has said it. */
  readonly current: string | null;
  /** The newer version, from `available` on. */
  readonly version: string | null;
  readonly installsItself: boolean;
  /** Of the download, in whole percent. */
  readonly percent: number;
  readonly failure: UpdateFailure | null;
  /** Whether the bar above the page is shown. */
  readonly bar: boolean;
};

/** The parts of the desktop app this module uses. */
export type DesktopUpdateHost = {
  readonly check: () => Promise<UpdateCheck>;
  readonly install: (onPercent: (percent: number) => void) => Promise<void>;
  readonly cancel: () => Promise<void>;
  readonly restart: () => Promise<void>;
  readonly openPage: (url: string) => Promise<void>;
};

const INITIAL: DesktopUpdateState = {
  phase: 'idle', current: null, version: null, installsItself: false, percent: 0, failure: null, bar: false,
};
const FAILURES: readonly UpdateFailure[] = ['unreachable', 'unreadable', 'untrusted', 'not-writable', 'cancelled', 'not-ready'];

let state = INITIAL;
let host: DesktopUpdateHost = tauriHost();
const listeners = new Set<() => void>();

function set(patch: Partial<DesktopUpdateState>) {
  state = { ...state, ...patch };
  for (const listener of listeners) listener();
}

const failureOf = (reason: unknown): UpdateFailure => FAILURES.find(failure => failure === reason) ?? 'unreadable';

/** While a version is coming or waits for the restart, another check would only lose it. */
const busy = () => state.phase === 'checking' || state.phase === 'downloading' || state.phase === 'installed';

/** The check at the start: silent without a connection, and about a version the user skipped. */
export async function checkAtStart(skippedVersion: string): Promise<void> {
  if (state.phase !== 'idle') return;
  await check(version => version !== skippedVersion, true);
}

/** The check asked for in Settings: it says how it went, and offers a skipped version again. */
export async function checkNow(): Promise<void> {
  await check(() => true, false);
}

async function check(wanted: (version: string) => boolean, silent: boolean) {
  if (busy()) return;
  set({ phase: 'checking', failure: null, bar: false });
  try {
    const { available, current, installsItself } = await host.check();
    set(available
      ? { phase: 'available', current, version: available, installsItself, bar: wanted(available) }
      : { phase: 'newest', current, version: null, installsItself });
  } catch (reason) {
    set(silent ? { phase: 'idle' } : { phase: 'check-failed', failure: failureOf(reason) });
  }
}

/** Update: the AppImage downloads and installs the new version; the other packages open the download page. */
export async function update(): Promise<void> {
  if (state.phase !== 'available' && state.phase !== 'install-failed') return;
  if (!state.installsItself) {
    await openReleasesPage();
    return;
  }
  set({ phase: 'downloading', percent: 0, failure: null, bar: true });
  try {
    await host.install(percent => { if (state.phase === 'downloading') set({ percent }); });
    set({ phase: 'installed' });
  } catch (reason) {
    const failure = failureOf(reason);
    set(failure === 'cancelled' ? { phase: 'available' } : { phase: 'install-failed', failure });
  }
}

export async function cancelDownload(): Promise<void> {
  await host.cancel().catch(() => undefined);
}

/** Later, and the end of "Skip this version": the bar goes until the next start or the next check by hand. */
export function hideBar(): void {
  set({ bar: false });
}

export async function restart(): Promise<void> {
  await host.restart().catch(() => undefined);
}

export async function openReleasesPage(): Promise<void> {
  // Nothing to undo when the system has no browser: the page simply does not open.
  await host.openPage(RELEASES_URL).catch(() => undefined);
}

export function subscribeDesktopUpdates(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export const getDesktopUpdateState = (): DesktopUpdateState => state;

/** The desktop app itself. Its modules are loaded on demand, so the web app's start does not carry them. */
function tauriHost(): DesktopUpdateHost {
  const core = () => import('@tauri-apps/api/core');
  return {
    check: async () => (await core()).invoke<UpdateCheck>('check_for_update'),
    install: async onPercent => {
      const { Channel, invoke } = await core();
      await invoke('install_update', { progress: new Channel<number>(onPercent) });
    },
    cancel: async () => (await core()).invoke('cancel_update'),
    restart: async () => (await core()).invoke('restart_after_update'),
    openPage: async url => (await import('@tauri-apps/plugin-opener')).openUrl(url),
  };
}

/** Test-only: starts over with a fake desktop app. */
export function resetDesktopUpdatesForTests(fake: DesktopUpdateHost = tauriHost()): void {
  state = INITIAL;
  host = fake;
  listeners.clear();
}
