// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * Tells the user when the page has frozen (owner's decision, 2026-12-30: after eight seconds). A frozen page can draw
 * nothing and hears no button, so the watching is done outside its thread, and what can be shown depends on where the
 * app runs:
 * - in the desktop app the Rust side watches, and asks in a window of its own whether to reload
 *   (src-tauri/src/freezing.rs);
 * - in Chromium browsers and Firefox a worker watches, and draws a notice on a canvas that lies over the page. It
 *   cannot offer a button: presses go to the frozen page;
 * - in Safari, and so in every browser on an iPhone, a worker's drawing reaches the screen only through the page's own
 *   thread, so nothing can be shown. Measured on 2026-12-31 in Chromium 159, Firefox 159 and WebKit 27.2; no service
 *   worker could replace a frozen page in any of them.
 */
import { isAppleMobile, isSafari } from '../device/apple';
import { englishShell } from '../language/languages/en/shell';
import { trustedScriptUrl } from '../security/trusted-types';
import { drawNotice, layOutNotice, NOTICE_FONTS, NOTICE_WIDTH } from './notice';
import { BEAT_MS } from './silence';
import type { WatcherMessage } from './watcher.worker';
import watcherUrl from './watcher.worker.ts?worker&url';

interface Watcher { beat(): void; rest(): void }

/** Says that the page answers for as long as it is in sight. */
export function keepSaying(watcher: Watcher, page: Pick<Document, 'visibilityState' | 'addEventListener'> = document): void {
  let timer: ReturnType<typeof setInterval> | null = null;
  const follow = () => {
    if (timer !== null) { clearInterval(timer); timer = null; }
    if (page.visibilityState === 'hidden') { watcher.rest(); return; }
    watcher.beat();
    timer = setInterval(() => watcher.beat(), BEAT_MS);
  };
  page.addEventListener('visibilitychange', follow);
  follow();
}

/** The desktop app's Rust side. The words go with every beat: it has no language of its own. */
async function desktopWatcher(): Promise<Watcher> {
  const { invoke } = await import('@tauri-apps/api/core');
  const { title, desktopBody: body, reload, wait } = englishShell.freeze;
  return {
    beat: () => void invoke('page_answers', { words: { title, body, reload, wait } }).catch(() => undefined),
    rest: () => void invoke('page_rests').catch(() => undefined),
  };
}

/** The notice as a picture, in the app's own colours and font. */
async function pictureOfNotice(scale: number): Promise<ImageBitmap | null> {
  await Promise.all(NOTICE_FONTS.map((font) => document.fonts?.load(font)));
  const canvas = document.createElement('canvas');
  const pen = canvas.getContext('2d');
  if (!pen) return null;
  const layout = layOutNotice(pen, { title: englishShell.freeze.title, body: englishShell.freeze.browserBody });
  canvas.width = NOTICE_WIDTH * scale; canvas.height = layout.height * scale;
  const style = getComputedStyle(document.documentElement);
  // The system's own colours stand in if the theme has not loaded.
  const color = (token: string, otherwise: string) => style.getPropertyValue(token).trim() || otherwise;
  drawNotice(pen, scale, layout, {
    surface: color('--surface-popover', 'Canvas'), border: color('--border-4', 'CanvasText'),
    ink: color('--ink-primary', 'CanvasText'), mutedInk: color('--ink-body', 'CanvasText'),
  });
  return createImageBitmap(canvas);
}

/** A worker with a canvas over the page, or null where its drawing would not be seen. */
async function browserWatcher(): Promise<Watcher | null> {
  if (isSafari(navigator.userAgent) || isAppleMobile(navigator) || typeof Worker === 'undefined') return null;
  const canvas = document.createElement('canvas');
  if (typeof canvas.transferControlToOffscreen !== 'function') return null;
  const scale = Math.min(Math.max(window.devicePixelRatio, 1), 2);
  const notice = await pictureOfNotice(scale);
  if (!notice) return null;
  // Its size never changes: a worker cannot resize it while the page is frozen.
  canvas.width = notice.width; canvas.height = notice.height;
  canvas.style.height = `${notice.height / scale}px`;
  canvas.className = 'app-freeze-notice';
  canvas.setAttribute('aria-hidden', 'true');
  document.body.append(canvas);
  const worker = new Worker(trustedScriptUrl(watcherUrl), { type: 'module' });
  const post = (message: WatcherMessage, transfer: Transferable[] = []) => worker.postMessage(message, transfer);
  const offscreen = canvas.transferControlToOffscreen();
  post({ type: 'start', canvas: offscreen, notice }, [offscreen, notice]);
  return { beat: () => post({ type: 'beat' }), rest: () => post({ type: 'rest' }) };
}

/** Starts the watch. Never fails: without it the app runs as before. */
export async function watchForFreezes(desktop: boolean): Promise<void> {
  try {
    const watcher = await (desktop ? desktopWatcher() : browserWatcher());
    if (watcher) keepSaying(watcher);
  } catch (error) { console.warn('The page is not watched for freezes.', error); }
}
