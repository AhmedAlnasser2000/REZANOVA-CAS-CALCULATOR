// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { readTabSession, savedWindows, tabSessionKey } from './tab-session';
import { openTabSession, type TabSession } from './tab-session-window';
import {
  closeWorkspaceInstance, createBlankWorkspaceInstance, createInitialWorkspaceInstancesState, renameWorkspaceInstance, updateWorkspaceInstanceSurfaceState,
  type WorkspaceInstancesState, type WorkspaceKind,
} from './workspace-instances';

/** One browser: what every window shares, with room for `room` characters. */
class Browser {
  private kept = new Map<string, string>(); private held = new Map<string, object>(); private waiting: (() => void)[] = []; room = Infinity; locks = true; time = 0;
  readonly local = {
    getItem: (key: string) => this.kept.get(key) ?? null, key: (index: number) => [...this.kept.keys()][index] ?? null,
    removeItem: (key: string) => { this.kept.delete(key); }, clear: () => this.kept.clear(),
    setItem: (key: string, value: string) => {
      const others = [...this.kept].reduce((sum, [name, text]) => sum + (name === key ? 0 : text.length), 0);
      if (others + value.length > this.room) throw new DOMException('full', 'QuotaExceededError');
      this.kept.set(key, value);
    },
  } as Storage;
  constructor() { Object.defineProperty(this.local, 'length', { get: () => this.kept.size }); }
  /** A window's own locks, which end with it. A slow one gets each answer `late` turns later. */
  window(late = 0) {
    const mine = new Set<string>(); const own = {}; const store = new Map<string, string>();
    const session = { getItem: (key: string) => store.get(key) ?? null, setItem: (key: string, value: string) => { store.set(key, value); }, removeItem: (key: string) => { store.delete(key); } } as Storage;
    const free = (name: string) => { if (this.held.get(name) === own) this.held.delete(name); mine.delete(name); this.waiting.splice(0).forEach((next) => next()); };
    const request = async (name: string, options: LockOptions, work: (lock: Lock | null) => unknown) => {
      for (let turns = late; turns > 0; turns -= 1) await Promise.resolve();
      while (this.held.has(name)) {
        if (options.ifAvailable) return work(null);
        await new Promise<void>((next, stop) => { this.waiting.push(next); options.signal?.addEventListener('abort', () => stop(new DOMException('late', 'AbortError'))); });
      }
      this.held.set(name, own); mine.add(name);
      try { return await work({ name, mode: 'exclusive' }); } finally { free(name); }
    };
    const reloads: number[] = []; const host = () => ({ local: this.local, session, locks: this.locks ? { request: request as unknown as LockManager['request'] } : null, now: () => (this.time += 1), reload: () => { reloads.push(1); } });
    return { open: () => openTabSession(host()), reloads, session, crash: () => { for (const name of [...mine]) free(name); } };
  }
}

const equation = (math: string) => ({ rows: [{ math }] });
function withTab(state: WorkspaceInstancesState | null, kind: WorkspaceKind, content: Record<string, unknown>, title?: string): WorkspaceInstancesState {
  let next = state ? createBlankWorkspaceInstance(state, kind) : createInitialWorkspaceInstancesState({}, kind);
  next = updateWorkspaceInstanceSurfaceState(next, next.activeInstanceId, content);
  return title ? renameWorkspaceInstance(next, next.activeInstanceId, title) : next;
}
const keep = (session: TabSession, state: WorkspaceInstancesState) => { session.remember(true); session.keep(state); session.hide(); };
const titles = (session: TabSession) => session.start()?.instances.map(({ title }) => title);

let browser: Browser;
beforeEach(() => { browser = new Browser(); });
afterEach(() => { vi.useRealTimers(); });

describe('the open tabs between two starts', () => {
  it('come back as they were: order, names, contents, the one in front and the closed ones', async () => {
    const window = browser.window(); const first = await window.open();
    expect(first.start()).toBeNull();
    let state = withTab(withTab(null, 'new-equation', equation('x=1'), 'Homework'), 'new-integration', { source: 'x' });
    state = withTab(state, 'new-equation', equation('y=2')); state = closeWorkspaceInstance(state, state.activeInstanceId);
    keep(first, state); first.leave();
    const next = (await window.open()).start()!;
    expect(next).toEqual({ ...state, undo: null });
    // A new tab gets an ID no tab had, the closed one included.
    const ids = new Set([...next.instances, ...next.closed.map(({ tab }) => tab)].map(({ id }) => id));
    expect(ids.has(createBlankWorkspaceInstance(next, 'new-equation').activeInstanceId)).toBe(false);
  });

  it('come back in a new window after the only one was closed, or stopped without a word', async () => {
    const first = browser.window(); const session = await first.open(); keep(session, withTab(null, 'new-equation', equation('x=1'), 'Homework')); first.crash();
    expect(titles(await browser.window().open())).toEqual(['Homework']);
  });

  it('are written a moment after the last change, once, and at once when the page is left', async () => {
    vi.useFakeTimers(); const window = browser.window(); const session = await window.open(); const write = vi.spyOn(browser.local, 'setItem');
    session.remember(true);
    let state = withTab(null, 'new-equation', equation('x')); session.keep(state);
    state = updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, equation('x=1')); session.keep(state);
    expect(write).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1_000); expect(write).toHaveBeenCalledTimes(1);
    // Once more when the page has got through its start.
    vi.advanceTimersByTime(9_000); expect(write).toHaveBeenCalledTimes(2);
    session.hide(); expect(write).toHaveBeenCalledTimes(2);
    session.keep(updateWorkspaceInstanceSurfaceState(state, state.activeInstanceId, equation('x=12'))); session.leave();
    expect(write).toHaveBeenCalledTimes(3);
  });

  it('are not written before the settings are known, and removed when they are not to be kept', async () => {
    const window = browser.window(); const session = await window.open(); const state = withTab(null, 'new-equation', equation('x=1'));
    session.keep(state); session.hide(); expect(browser.local.length).toBe(0);
    session.remember(true); expect(savedWindows(browser.local)).toHaveLength(1);
    session.remember(false); expect(browser.local.length).toBe(0);
    session.keep(withTab(state, 'new-equation', equation('y=2'))); session.leave(); expect(browser.local.length).toBe(0);
    expect((await window.open()).start()).toBeNull();
  });

  it('give up the closed tabs first when the browser is full, and say when the open ones do not fit', async () => {
    const session = await browser.window().open(); const told: boolean[] = []; session.onRoom((fits) => told.push(fits));
    let state = withTab(null, 'new-equation', equation('x=1'));
    for (const size of [900, 900]) { state = withTab(state, 'new-equation', equation('y'.repeat(size))); state = closeWorkspaceInstance(state, state.activeInstanceId); }
    browser.room = 2_000; keep(session, state);
    expect(readTabSession(browser.local.getItem(tabSessionKey('1')))?.closed).toHaveLength(1);
    expect(told).toEqual([]);
    session.keep(withTab(state, 'new-equation', equation('z'.repeat(4_000)))); session.hide(); expect(told).toEqual([false]);
    // What was saved last stays.
    expect(readTabSession(browser.local.getItem(tabSessionKey('1')))?.tabs).toHaveLength(1);
    session.keep(state); session.hide(); expect(told).toEqual([false, true]);
  });

  it('open behind an empty tab after the app stopped on an error, once', async () => {
    const window = browser.window(); const session = await window.open(); keep(session, withTab(null, 'graphing', { bad: true }, 'Trouble'));
    session.markStopped(); session.leave();
    const next = await window.open(); const start = next.start()!;
    expect(titles(next)).toEqual(['Trouble', 'Equation']); expect(start.activeInstanceId).toBe(start.instances[1].id);
    next.markRunning(); keep(next, start); next.leave();
    expect(titles(await window.open())).toEqual(['Trouble', 'Equation']);
  });

  it('open behind an empty tab after a start that never got through, and not after one that did', async () => {
    vi.useFakeTimers(); const window = browser.window(); keep(await window.open(), withTab(null, 'graphing', {}, 'Heavy')); window.crash(); vi.clearAllTimers();
    // The page hangs while it draws this tab, before the settings are known.
    expect(titles(await window.open())).toEqual(['Heavy']); window.crash(); vi.clearAllTimers();
    const next = await window.open(); expect(titles(next)).toEqual(['Heavy', 'Equation']);
    next.keep(next.start()!); next.remember(true); vi.advanceTimersByTime(5_000); window.crash();
    expect(titles(await window.open())).toEqual(['Heavy', 'Equation']);
  });

  it('come back at once when the page is reloaded before the settings are known', async () => {
    const window = browser.window(); keep(await window.open(), withTab(null, 'new-equation', equation('x=1'), 'Homework')); window.crash();
    (await window.open()).leave(); expect(titles(await window.open())).toEqual(['Homework']);
  });

  it('start empty when the browser blocks what a site keeps, and every lock with it', async () => {
    const refused = { request: () => Promise.reject(new DOMException('blocked', 'SecurityError')) } as unknown as LockManager;
    const host = { session: null, locks: refused, now: () => 0, reload: () => undefined };
    expect((await openTabSession({ ...host, local: null })).start()).toBeNull();
    expect((await openTabSession({ ...host, local: browser.local })).start()).toBeNull();
  });

  it('come back however long a name is', async () => {
    const window = browser.window(); const session = await window.open(); const name = 'a'.repeat(5_000);
    keep(session, withTab(null, 'new-equation', equation('x=1'), name)); session.leave(); expect(titles(await window.open())).toEqual([name]);
  });

  it('keep the newest tabs for "Try again" on the page that stopped, also when nothing is saved', async () => {
    const session = await browser.window().open(); session.keep(withTab(null, 'graphing', { bad: true }, 'Trouble')); session.markStopped();
    expect(titles(session)).toEqual(['Trouble', 'Equation']); expect(browser.local.length).toBe(0);
  });

  it('number a new tab after all others, also when the saved count is wrong', () => {
    const { tabs, ...rest } = readTabSession(JSON.stringify({ version: 1, savedAt: 0, activeId: '', nextOrder: 1, closed: [], tabs: [{
      id: 'a', workspaceKind: 'graphing', title: 'Graphing', titleSource: 'default', order: 7, createdAt: 0, updatedAt: 0, lastActivatedAt: 0, surfaceState: null }] }))!;
    expect(tabs).toHaveLength(1); expect(rest.nextOrder).toBe(8);
  });

  it('leave out a damaged tab and keep the others', async () => {
    const window = browser.window(); const session = await window.open(); keep(session, withTab(withTab(null, 'new-equation', equation('x=1'), 'Good'), 'new-equation', equation('y=1'), 'Bad'));
    session.leave(); const saved = JSON.parse(browser.local.getItem(tabSessionKey('1'))!); saved.tabs[1].workspaceKind = 'unknown'; saved.tabs.push(saved.tabs[0], null, { id: 3 });
    browser.local.setItem(tabSessionKey('1'), JSON.stringify(saved));
    expect(titles(await window.open())).toEqual(['Good']);
    expect(['', '{', '[]', '{"version":2,"tabs":[]}', '{"version":1,"tabs":[]}'].map(readTabSession)).toEqual([null, null, null, null, null]);
  });
});

describe('several windows', () => {
  const homework = withTab(null, 'new-equation', equation('x=1'), 'Homework'); const physics = withTab(null, 'new-equation', equation('v=1'), 'Physics');

  it('keep their own tabs, and a new one beside an open one starts empty', async () => {
    const one = browser.window(); const two = browser.window();
    const first = await one.open(); keep(first, homework); const second = await two.open(); expect(second.start()).toBeNull(); keep(second, physics);
    first.leave(); second.leave();
    expect(titles(await two.open())).toEqual(['Physics']); expect(titles(await one.open())).toEqual(['Homework']);
  });

  it('get every tab once when a quick one starts at any moment while a slow one looks for them', async () => {
    for (let moment = 0; moment < 80; moment += 1) {
      browser = new Browser(); const one = browser.window(); const two = browser.window(); keep(await one.open(), homework); keep(await two.open(), physics); one.crash(); two.crash();
      const slow = browser.window(12).open(); for (let turn = 0; turn < moment; turn += 1) await Promise.resolve();
      const both = await Promise.all([slow, browser.window().open()]);
      expect(both.flatMap((session) => titles(session) ?? []).sort(), `at ${moment}`).toEqual(['Homework', 'Physics']);
    }
  });

  it('come together in the next one after all were closed, without empty tabs and with IDs of their own', async () => {
    const one = browser.window(); const two = browser.window(); const first = await one.open(); const second = await two.open();
    keep(first, withTab(homework, 'new-equation', equation(''))); keep(second, physics); one.crash(); two.crash();
    const next = await browser.window().open();
    expect(titles(next)).toEqual(['Physics', 'Homework']);
    expect(new Set(next.start()!.instances.map(({ id }) => id)).size).toBe(2);
    expect(savedWindows(browser.local)).toHaveLength(1);
  });

  it('the one closed last comes back in front, but not when it was empty', async () => {
    const one = browser.window(); const two = browser.window(); const first = await one.open(); const second = await two.open(); keep(first, homework); keep(second, physics);
    second.leave(); first.leave(); two.crash(); one.crash();
    const next = browser.window(); const session = await next.open(); expect(titles(session)).toEqual(['Homework', 'Physics']); keep(session, session.start()!);
    const empty = await browser.window().open(); keep(empty, withTab(null, 'new-equation', equation(''))); session.leave(); empty.leave(); await new Promise((done) => { setTimeout(done); });
    expect(titles(await browser.window().open())).toEqual(['Homework', 'Physics']);
  });

  it('lose and double nothing when there is no room to put their tabs together', async () => {
    const one = browser.window(); const two = browser.window(); keep(await one.open(), homework); keep(await two.open(), physics); one.crash(); two.crash();
    browser.room = 0; const last = browser.window(); expect(titles(await last.open())).toEqual(['Physics']); last.crash();
    expect(savedWindows(browser.local)).toHaveLength(2);
    browser.room = Infinity; expect(titles(await browser.window().open())).toEqual(['Physics', 'Homework']);
  });

  it('do not share tabs when one is copied: the copy starts empty', async () => {
    const one = browser.window(); keep(await one.open(), homework);
    // The browser copies the window's own storage too.
    const copy = browser.window(); copy.session.setItem('rezanova.window', one.session.getItem('rezanova.window')!);
    expect((await copy.open()).start()).toBeNull();
  });

  it('a reloaded page waits for its old self to let go', async () => {
    const window = browser.window(); const session = await window.open(); keep(session, homework);
    // The next page starts while the old one still holds its tabs, and gets them as soon as it lets go.
    window.session.setItem('rezanova.window', 'left:1'); const next = window.open(); await Promise.resolve(); session.leave();
    expect(titles(await next)).toEqual(['Homework']);
  });

  it('a page that crashed, or that the browser put away, finds its own tabs again beside an open window', async () => {
    keep(await browser.window().open(), homework); const window = browser.window(); keep(await window.open(), physics); window.crash();
    // A window opened in the meantime does not take them.
    expect((await browser.window().open()).start()).toBeNull();
    expect(titles(await window.open())).toEqual(['Physics']);
  });

  it('a page that comes back from the browser’s memory goes on under its number, or a new one when that was taken', async () => {
    const window = browser.window(); const session = await window.open(); keep(session, homework); session.leave(); await session.comeBack();
    expect((await browser.window().open()).start()).toBeNull();
    session.leave(); await new Promise((done) => { setTimeout(done); }); const other = await browser.window().open(); expect(titles(other)).toEqual(['Homework']);
    await session.comeBack(); session.keep(physics); session.hide();
    expect(savedWindows(browser.local).map(({ slot }) => titlesIn(slot))).toEqual(expect.arrayContaining([['Homework'], ['Physics']]));
  });

  it('a page that comes back gives way to a later page of its window, whose work is newer', async () => {
    const window = browser.window(); const old = await window.open(); keep(old, homework); old.leave();
    const later = await window.open(); keep(later, withTab(homework, 'new-equation', equation('x=2'), 'Newer')); later.leave();
    await old.comeBack(); expect(window.reloads).toHaveLength(1); old.leave();
    expect(titles(await window.open())).toEqual(['Homework', 'Newer']);
  });

  it('a page that comes back never writes over a window that was closed in the meantime', async () => {
    const window = browser.window(); const session = await window.open(); keep(session, homework); session.leave(); await new Promise((done) => { setTimeout(done); });
    expect(titles(await browser.window().open())).toEqual(['Homework']); const other = browser.window(); keep(await other.open(), physics); other.crash();
    await session.comeBack(); expect(titlesIn('1')).toEqual(['Homework']); expect(titlesIn('2')).toEqual(['Physics']); expect(titlesIn('3')).toEqual(['Homework']);
  });
  const titlesIn = (slot: string) => readTabSession(browser.local.getItem(tabSessionKey(slot)))?.tabs.map(({ title }) => title);

  it('never write over one another without the browser’s locks, and a tab both held stays one', async () => {
    browser.locks = false; const one = browser.window(); const two = browser.window(); const first = await one.open(); keep(first, homework);
    const second = await two.open(); expect(titles(second)).toEqual(['Homework']); keep(second, withTab(second.start(), 'new-equation', equation('b=2'), 'Second'));
    keep(first, withTab(homework, 'new-equation', equation('a=1'), 'First'));
    first.leave(); expect(titles(await one.open())).toEqual(['Homework', 'First']);
    second.leave(); expect(titles(await browser.window().open())!.sort()).toEqual(['First', 'Homework', 'Second']);
  });

  it('go on saving when remembering is switched off and on again', async () => {
    const first = await browser.window().open(); const second = await browser.window().open(); keep(first, homework); keep(second, physics);
    first.remember(false); expect(browser.local.length).toBe(0); first.remember(true); second.hide();
    expect(savedWindows(browser.local)).toHaveLength(2);
  });
});

describe('the drafts Equation and Integration kept before', () => {
  const limits = { work: 5, allocation: 7 };
  beforeEach(() => {
    browser.local.setItem('rezanova.new-equation.drafts.v2', JSON.stringify([{ title: 'Equation', draft: { rows: [{ math: 'x=1' }], targets: null, domain: 'real', style: 'exact', limits } }]));
    browser.local.setItem('rezanova.new-integration.drafts.v2', JSON.stringify([{ title: 'My integral', formulaView: 'full', draft: { source: 'x', limits } }]));
  });

  it('become tabs once, and are removed only after the tabs are saved', async () => {
    const window = browser.window(); const session = await window.open(); const state = session.start()!;
    expect(titles(session)).toEqual(['Equation', 'My integral']); expect(state.activeInstanceId).toBe(state.instances[0].id);
    expect(state.instances[1].surfaceState).toMatchObject({ source: 'x', formulaView: 'full' });
    expect(browser.local.length).toBe(2);
    keep(session, closeWorkspaceInstance(state, state.instances[1].id)); expect(browser.local.length).toBe(1);
    session.leave(); expect(titles(await window.open())).toEqual(['Equation']);
  });

  it('stay when the tabs could not be saved', async () => {
    const before = browser.local.length; const session = await browser.window().open(); browser.room = 0; keep(session, session.start()!);
    expect(browser.local.length).toBe(before);
  });

  it('go to one of two windows that start together', async () => {
    const both = await Promise.all([browser.window().open(), browser.window().open()]);
    expect(both.map((session) => titles(session)?.length)).toEqual([2, undefined]);
  });

  it('are removed too when tabs are not to be kept', async () => {
    (await browser.window().open()).remember(false); expect(browser.local.length).toBe(0);
  });
});
