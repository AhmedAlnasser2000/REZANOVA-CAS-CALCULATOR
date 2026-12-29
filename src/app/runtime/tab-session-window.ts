// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { flushSync } from 'react-dom';
import { tabHasWork } from './closed-tabs';
import { handOverPendingWork } from './pending-work';
import {
  readTabSession,
  removeOlderDrafts,
  savedWindows,
  stateFromOlderDrafts,
  stateFromTabSession,
  TAB_SESSION_PREFIX,
  tabSessionKey,
  tabSessionOf,
  withEmptyTabInFront,
  withTabsOf,
  writeTabSession,
} from './tab-session';
import type { WorkspaceInstancesState } from './workspace-instances';

/**
 * Which saved tabs are this window's, kept with the window itself: `open:3`, and `left:3` once the page has gone away.
 * A reloaded page finds its tabs by it, also after a crash. A copy of an open window has it too, but not the lock.
 */
const OWN_KEY = 'rezanova.window';
const LOCK_PREFIX = TAB_SESSION_PREFIX;
/** How long a reloaded page waits for its old self to let go of its tabs. The old page lets go before it is left. */
const HANDOVER_MS = 1_000;

type Host = {
  /** Null where the browser keeps nothing (blocked storage). */
  local: Storage | null;
  session: Storage | null;
  /** Null in older browsers: then every window counts as the only one. */
  locks: Pick<LockManager, 'request'> | null;
  now: () => number;
  reload: () => void;
};

const storageOf = (read: () => Storage) => { try { return read(); } catch { return null; } };
export const browserTabHost = (): Host => ({
  local: storageOf(() => window.localStorage),
  session: storageOf(() => window.sessionStorage),
  locks: navigator.locks ?? null,
  now: Date.now,
  reload: () => window.location.reload(),
});

/** `release` ends when the browser has let go too. */
type Hold = { release: () => Promise<unknown> };

const FREE: Hold = { release: () => Promise.resolve() };

/** Holds the number `slot` for as long as this window lives, or until it is released. Null when another window has it. */
function hold({ locks }: Host, slot: string, wait: boolean): Promise<Hold | null> {
  if (!locks) return Promise.resolve(FREE);
  return new Promise((resolve) => {
    const patience = new AbortController(); if (wait) setTimeout(() => patience.abort(), HANDOVER_MS);
    const options = wait ? { signal: patience.signal } : { ifAvailable: true };
    const held: Promise<unknown> = locks.request(`${LOCK_PREFIX}${slot}`, options, (lock) => {
      if (!lock) { resolve(null); return undefined; }
      return new Promise<void>((letGo) => resolve({ release: () => { letGo(); return held; } }));
      // A browser that blocks site data refuses every lock: that is no other window's doing.
    }).catch(() => resolve(patience.signal.aborted ? null : FREE));
  });
}

/** This window's tabs between one start and the next. */
export type TabSession = {
  /** The tabs to open: the saved ones, or after an error the newest. Null for a first start: one empty tab. */
  start: () => WorkspaceInstancesState | null;
  /** Hands over the newest tabs. They are written a moment later, so typing and moving a graph write once. */
  keep: (state: WorkspaceInstancesState) => void;
  /**
   * What Settings say: `null` until they are loaded, and nothing is written before that. Switched off, everything any
   * window saved is removed.
   */
  remember: (on: boolean | null) => void;
  /** The page is out of sight and may never be shown again: writes at once what is still waiting. */
  hide: () => void;
  /** The app runs. */
  markRunning: () => void;
  /** The app stopped on an error: the next start opens an empty tab in front, so the same page cannot stop it again. */
  markStopped: () => void;
  /** The page goes away: the next page in this window takes its tabs over. */
  leave: () => void;
  /** The page comes back as it was, from the browser's own memory. */
  comeBack: () => Promise<void>;
  /** Called when the open tabs stop fitting in the room the browser gives, and when they fit again. */
  onRoom: (listener: (fits: boolean) => void) => void;
};

const WRITE_AFTER_MS = 400;
/** A page that still answers after this long has got through its start. */
const STARTED_AFTER_MS = 5_000;

/** The number a window has, what is saved under it, and the tabs in it. */
type Place = { slot: string; held: Hold | null; saved: string | null; tabs: WorkspaceInstancesState | null; fromOlderDrafts?: boolean };

function sessionFor(host: Host, place: Place): TabSession {
  const { local } = host;
  let { slot, held, saved, tabs: latest } = place; let olderDrafts = place.fromOlderDrafts === true; let letGo: Promise<unknown> = Promise.resolve();
  let written: string | null = null; let remembering: boolean | null = null; let stopped = false; let starting = true; let outdated = false;
  let timer: ReturnType<typeof setTimeout> | null = null; let fits = true; let tellRoom: (fits: boolean) => void = () => undefined;

  const stored = () => local?.getItem(tabSessionKey(slot)) ?? null;
  const mark = (state: 'open' | 'left') => { try { host.session?.setItem(OWN_KEY, `${state}:${slot}`); } catch { /* the next page starts as a new window */ } };
  /**
   * Saved tabs say from the first moment that their page did not get through its start, until it has. A page that hangs
   * on the tab in front cannot say it any more, and would hang again each time.
   */
  const trouble = () => stopped || starting;

  const write = () => {
    if (timer !== null) { clearTimeout(timer); timer = null; }
    if (!local || outdated || remembering === false) return;
    if (remembering === null) {
      // The settings are not known yet: only the mark changes on what is saved already.
      const before = saved !== null && stored() === saved ? readTabSession(saved) : null;
      if (before && Boolean(before.stopped) !== trouble()) saved = writeTabSession(local, slot, { ...before, stopped: trouble() || undefined }) ?? saved;
      return;
    }
    if (!latest) return;
    // The time of saving says nothing about a change, so it is not compared.
    const now = JSON.stringify(tabSessionOf(latest, 0, trouble())); const there = stored();
    if (now === written && there === saved) return;
    // Never over what this window neither read nor wrote: then it goes on under a number of its own.
    if (there !== null && there !== saved) { slot = unusedSlot(local); mark('open'); }
    const text = writeTabSession(local, slot, tabSessionOf(latest, host.now(), trouble()));
    if (text !== null) saved = text;
    written = text === null ? null : now;
    if (text !== null && olderDrafts) { olderDrafts = false; removeOlderDrafts(local); }
    if ((text !== null) !== fits) { fits = !fits; tellRoom(fits); }
  };

  const started = () => { starting = false; write(); };
  mark('open'); write(); if (local) setTimeout(started, STARTED_AFTER_MS);
  return {
    start: () => (latest && stopped ? withEmptyTabInFront(latest) : latest),
    keep: (state) => { if (state === latest) return; latest = state; timer ??= setTimeout(write, WRITE_AFTER_MS); },
    remember: (on) => {
      if (on === remembering) return;
      remembering = on;
      if (on) write();
      if (on !== false || !local) return;
      written = null; saved = null; olderDrafts = false;
      for (const window of savedWindows(local)) local.removeItem(tabSessionKey(window.slot));
      removeOlderDrafts(local);
    },
    hide: started,
    markRunning: () => { stopped = false; },
    markStopped: () => { stopped = true; write(); },
    leave: () => {
      // Also when nothing changed: the window closed last is the one that comes back.
      starting = false; written = null; write(); mark('left');
      if (held) { letGo = held.release(); held = null; }
    },
    comeBack: async () => {
      mark('open'); if (held) return;
      await letGo; held = await hold(host, slot, false);
      // Another window has taken these tabs over in the meantime: this one keeps what it shows, under a new number.
      if (!held) { ({ slot, held } = await freeSlot(host)); saved = null; written = null; mark('open'); write(); return; }
      // A later page of this window went on with them: what this one shows is old.
      const there = stored(); if (there !== null && there !== saved) { outdated = true; host.reload(); }
    },
    onRoom: (listener) => { tellRoom = listener; if (!fits) listener(false); },
  };
}

/** The lowest number nothing is saved under. */
function unusedSlot(local: Storage) {
  for (let number = 1; ; number += 1) if (local.getItem(tabSessionKey(String(number))) === null) return String(number);
}

/** The lowest number no window uses and nothing is saved under. */
async function freeSlot(host: Host): Promise<{ slot: string; held: Hold }> {
  for (let number = 1; ; number += 1) {
    const slot = String(number);
    if (host.local?.getItem(tabSessionKey(slot)) != null) continue;
    const held = await hold(host, slot, false); if (held) return { slot, held };
  }
}

/**
 * Finds this window's tabs. A reloaded window takes its own back. A window opened beside another starts empty. The first
 * one after all were closed takes the tabs of the one used last, and with them the tabs with work of the others. The
 * browser's locks say which windows are open: they end with their page, also when it crashes.
 */
export async function openTabSession(host: Host = browserTabHost()): Promise<TabSession> {
  if (!host.local) return inMemory();
  // One window after the other: two that start together would each take the other for an open one.
  const turn = await hold(host, 'start', true);
  try { return await findTabs(host, host.local); } finally { void turn?.release(); }
}

async function findTabs(host: Host, local: Storage): Promise<TabSession> {
  const { session } = host;
  const textOf = (slot: string) => local.getItem(tabSessionKey(slot)); const read = (slot: string) => readTabSession(textOf(slot));
  const [, state, own] = /^(open|left):(\d+)$/u.exec(session?.getItem(OWN_KEY) ?? '') ?? [];
  if (own && read(own)) {
    const held = await hold(host, own, state === 'left'); const saved = held && read(own);
    if (saved) return sessionFor(host, { slot: own, held, saved: textOf(own), tabs: stateFromTabSession(saved) });
    void held?.release();
  }

  const all = savedWindows(local); const closed: { slot: string; held: Hold }[] = [];
  for (const { slot } of all) { const held = await hold(host, slot, false); if (held) closed.push({ slot, held }); }
  // What cannot be read any more is given up.
  for (const { held, slot } of closed) if (!read(slot)) { local.removeItem(tabSessionKey(slot)); void held.release(); }
  const readable = closed.filter(({ slot }) => read(slot));
  // The last window with work in it: an empty one opened beside it does not take its place.
  const last = readable.find(({ slot }) => read(slot)!.tabs.some(tabHasWork)) ?? readable[0];
  if (!last || closed.length < all.length) {
    for (const { held } of readable) void held.release();
    const { held, slot } = await freeSlot(host);
    // Of two windows that start together, one takes the older drafts.
    const drafts = all.length === 0 && slot === '1' ? stateFromOlderDrafts(local) : null;
    return sessionFor(host, { slot, held, saved: null, tabs: drafts, fromOlderDrafts: drafts !== null });
  }
  const others = readable.filter((one) => one !== last); let tabs = stateFromTabSession(read(last.slot)!);
  if (others.length > 0) {
    // The others are given up only once their tabs are safely among this window's. Without room they wait for a next time.
    const together = others.reduce((sum, { slot }) => withTabsOf(sum, read(slot)!), tabs);
    if (writeTabSession(local, last.slot, tabSessionOf(together, host.now())) !== null) {
      tabs = together; for (const { slot } of others) local.removeItem(tabSessionKey(slot));
    }
    for (const { held } of others) void held.release();
  }
  return sessionFor(host, { ...last, saved: textOf(last.slot), tabs });
}

/** Without a browser to keep anything: the tabs last as long as the page. */
const inMemory = () => sessionFor({ local: null, session: null, locks: null, now: Date.now, reload: () => undefined }, { slot: '1', held: null, saved: null, tabs: null });

let current: TabSession | null = null;
/** The session the page was started with (main.tsx), or one that keeps nothing. */
export const currentTabSession = () => (current ??= inMemory());
export const setCurrentTabSession = (session: TabSession | null) => { current = session; };

// What a page still holds back reaches the tabs, and through them this session, before anything is written.
const collect = () => flushSync(handOverPendingWork);
/** WebKitGTK puts what a page stores on the disk up to half a second later, and not at all when the app ends first. */
const STORED_AFTER_MS = 750;
/** A save that hangs does not keep the app open. */
const SAVED_AT_LATEST_MS = 2_500;
const after = (ms: number) => new Promise((resolve) => { setTimeout(resolve, ms); });

/** The desktop app is about to close or to restart: ends when everything typed so far is on the disk. */
export async function saveBeforeExit(): Promise<void> {
  const saving = collect(); currentTabSession().leave();
  await Promise.all([Promise.race([saving, after(SAVED_AT_LATEST_MS)]), after(STORED_AFTER_MS)]);
}

/** Finds this window's tabs before the app is drawn, so it opens with them. Never fails: without them it starts empty. */
export async function startTabSession() {
  const session = await openTabSession().catch(inMemory); setCurrentTabSession(session);
  window.addEventListener('pagehide', () => { void collect(); session.leave(); });
  window.addEventListener('pageshow', (event) => { if (event.persisted) void session.comeBack(); });
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') { void collect(); session.hide(); } });
  if (document.visibilityState === 'hidden') session.hide();
}
