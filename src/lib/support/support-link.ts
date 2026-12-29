// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// SPONSOR1: the Menu's Support REZANOVA item. The web app opens the page in a separate tab with no opener and no
// referrer, so the page cannot reach back into the app. The desktop app hands the address to the system browser
// through Tauri's opener plugin, whose permission in src-tauri/capabilities/default.json allows this address and the
// GitHub Sponsors one, and the releases page for updates (RELEASE4), only.

export const SUPPORT_URL = 'https://www.patreon.com/REZANOVACAS';

type SupportHost = {
  isTauri: boolean;
  openInBrowser: (url: string) => void;
  openInTauri: (url: string) => Promise<void>;
};

function runsInTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

function openInBrowserTab(url: string): void {
  window.open(url, '_blank', 'noopener,noreferrer');
}

async function openInSystemBrowser(url: string): Promise<void> {
  // Loaded on demand so the web app's startup bundle does not carry the plugin.
  const { openUrl } = await import('@tauri-apps/plugin-opener');
  await openUrl(url);
}

export async function openSupportPage(host: Partial<SupportHost> = {}): Promise<void> {
  const isTauri = host.isTauri ?? runsInTauri();
  if (!isTauri) {
    (host.openInBrowser ?? openInBrowserTab)(SUPPORT_URL);
    return;
  }
  try {
    await (host.openInTauri ?? openInSystemBrowser)(SUPPORT_URL);
  } catch {
    // Nothing to undo: the Menu has closed and the page simply does not open.
  }
}
