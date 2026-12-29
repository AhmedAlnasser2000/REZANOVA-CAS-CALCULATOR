// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { saveBeforeExit } from './tab-session-window';

/**
 * The desktop app asks before its window closes (src-tauri/src/closing.rs) and waits for the answer, at most three
 * seconds. A closing WebKitGTK window ends the page without its `pagehide`, and what was typed last would be lost.
 */
export async function saveWhenDesktopCloses(): Promise<void> {
  const [{ listen }, { invoke }] = await Promise.all([import('@tauri-apps/api/event'), import('@tauri-apps/api/core')]);
  await listen('save-before-close', () => void saveBeforeExit().finally(() => void invoke('saved_before_close')));
}
