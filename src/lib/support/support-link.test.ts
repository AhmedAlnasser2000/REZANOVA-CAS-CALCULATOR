// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync } from 'node:fs';
import { describe, expect, it, vi } from 'vitest';
import { RELEASES_URL } from '../desktop-updates/desktop-updates';
import { openSupportPage, SUPPORT_URL } from './support-link';

describe('openSupportPage', () => {
  it('points at the Patreon page', () => {
    expect(SUPPORT_URL).toBe('https://www.patreon.com/REZANOVACAS');
  });

  it('opens a separate browser tab with no link back to the app on the web', async () => {
    const openInBrowser = vi.fn();
    const openInTauri = vi.fn(async () => undefined);
    await openSupportPage({ isTauri: false, openInBrowser, openInTauri });
    expect(openInBrowser).toHaveBeenCalledWith(SUPPORT_URL);
    expect(openInTauri).not.toHaveBeenCalled();
  });

  it('hands the address to the system browser in the desktop app', async () => {
    const openInBrowser = vi.fn();
    const openInTauri = vi.fn(async () => undefined);
    await openSupportPage({ isTauri: true, openInBrowser, openInTauri });
    expect(openInTauri).toHaveBeenCalledWith(SUPPORT_URL);
    expect(openInBrowser).not.toHaveBeenCalled();
  });

  it('settles quietly when the desktop app refuses or fails to open the page', async () => {
    const openInTauri = vi.fn(async () => { throw new Error('forbidden'); });
    await expect(openSupportPage({ isTauri: true, openInBrowser: vi.fn(), openInTauri })).resolves.toBeUndefined();
  });

  it('lets the desktop app open the two support pages and the releases page only: no other address, file or chosen program', () => {
    // A script injected into the desktop app could otherwise launch any address, file or protocol handler.
    const capability = JSON.parse(readFileSync('src-tauri/capabilities/default.json', 'utf8')) as
      { permissions: (string | { identifier: string; allow?: unknown[] })[] };
    const opener = capability.permissions.filter(entry =>
      (typeof entry === 'string' ? entry : entry.identifier).startsWith('opener:'));
    expect(opener).toEqual([{
      identifier: 'opener:allow-open-url',
      allow: [{ url: SUPPORT_URL }, { url: 'https://github.com/sponsors/AhmedAlnasser2000' }, { url: RELEASES_URL }],
    }]);
  });
});
