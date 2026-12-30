// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/// <reference lib="webworker" />
/**
 * Watches the page from outside its thread, and shows the notice on it when it has frozen (see watch-page.ts). The
 * notice comes as a finished picture: in Chromium a worker that writes text waits for the page's thread to find the
 * font, and nothing appeared for as long as the page was frozen.
 */
import { LOOK_MS, Silence } from './silence';

export type WatcherMessage =
  | { type: 'start'; canvas: OffscreenCanvas; notice: ImageBitmap }
  | { type: 'beat' }
  | { type: 'rest' };

const silence = new Silence();
let show = () => {};
let hide = () => {};

self.onmessage = ({ data }: MessageEvent<WatcherMessage>) => {
  if (data.type === 'start') {
    const { canvas, notice } = data;
    const pen = canvas.getContext('2d');
    if (!pen) return;
    show = () => pen.drawImage(notice, 0, 0);
    hide = () => pen.clearRect(0, 0, canvas.width, canvas.height);
    // The page has to take in one drawing while it is well; later ones need no help from it.
    hide();
  } else if (data.type === 'rest') silence.rest();
  else if (silence.beat()) hide();
};
setInterval(() => { if (silence.look()) show(); }, LOOK_MS);
