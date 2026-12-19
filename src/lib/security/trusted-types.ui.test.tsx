// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

type Rules = {
  createHTML?: (text: string) => string;
  createScript?: (text: string) => string;
  createScriptURL?: (text: string) => string;
};

/** Stands in for the browser's `trustedTypes`: records what is created, and refuses a name created twice. */
function fakeTrustedTypes() {
  const created = new Map<string, Rules>();
  const used: Array<[policy: string, text: string]> = [];
  return {
    created,
    used,
    createPolicy(name: string, rules: Rules) {
      if (created.has(name)) throw new TypeError(`Policy "${name}" already exists`);
      created.set(name, rules);
      return {
        name,
        createHTML: (text: string) => {
          used.push([name, text]);
          return rules.createHTML!(text);
        },
        createScript: (text: string) => rules.createScript!(text),
        createScriptURL: (text: string) => rules.createScriptURL!(text),
      };
    },
  };
}

const load = () => import('./trusted-types');
const ORIGIN = window.location.origin;

describe('with Trusted Types in the browser', () => {
  let trustedTypes: ReturnType<typeof fakeTrustedTypes>;

  beforeEach(() => {
    vi.resetModules();
    trustedTypes = fakeTrustedTypes();
    vi.stubGlobal('trustedTypes', trustedTypes);
  });
  afterEach(() => vi.unstubAllGlobals());

  it('creates the four policies once, however often it is asked', async () => {
    const { installTrustedTypes } = await load();
    installTrustedTypes();
    installTrustedTypes();
    expect([...trustedTypes.created.keys()].sort()).toEqual(['default', 'rezanova-html', 'rezanova-inert', 'rezanova-script-url']);
  });

  it('our own HTML passes when safe and is refused, with the reason, when not', async () => {
    const { installTrustedTypes, trustedHtml } = await load();
    installTrustedTypes();
    expect(trustedHtml('<span class="ML__base">x</span>')).toBe('<span class="ML__base">x</span>');
    expect(() => trustedHtml('<span>x</span><script>1</script>')).toThrow(new TypeError('unsafe HTML: <script>'));
    expect(() => trustedHtml('<img src=x onerror=1>')).toThrow(/unsafe HTML: the onerror attribute on <img>/u);
  });

  it('the catch-all cleans unsafe library HTML and passes safe HTML through unchanged', async () => {
    const { installTrustedTypes } = await load();
    installTrustedTypes();
    const catchAll = trustedTypes.created.get('default')!;
    // Pasted from Word or a browser: the text must still arrive.
    expect(catchAll.createHTML!('<meta charset=utf-8><p>hi</p><script>window.__pwned = 1</script>')).toBe('<p>hi</p>');
    expect(catchAll.createHTML!('<b onclick=1>b</b>')).toBe('<b>b</b>');
    const safe = '<span title="a>b" style="top:1px">once = 2</span>';
    expect(catchAll.createHTML!(safe)).toBe(safe);
    expect(catchAll.createHTML!('')).toBe('');
  });

  it('remembers its verdict on a string it has just judged, for the last 64, so a repeated write costs nothing', async () => {
    const { installTrustedTypes, trustedHtml } = await load();
    installTrustedTypes();
    const catchAll = trustedTypes.created.get('default')!;
    const parses = () => trustedTypes.used.filter(([policy]) => policy === 'rezanova-inert').length;

    const keyboard = '<div class="ML__keyboard"><span>7</span></div>';
    expect(catchAll.createHTML!(keyboard)).toBe(keyboard);
    expect(catchAll.createHTML!(keyboard)).toBe(keyboard);
    expect(parses()).toBe(1);

    // An unsafe string is cleaned the same way every time.
    expect(catchAll.createHTML!('<b onclick=1>b</b>')).toBe('<b>b</b>');
    expect(catchAll.createHTML!('<b onclick=1>b</b>')).toBe('<b>b</b>');
    expect(parses()).toBe(2);

    // Our own policy shares nothing with the catch-all: what the catch-all would clean, it still refuses.
    expect(() => trustedHtml('<b onclick=1>b</b>')).toThrow(/unsafe HTML/u);
    expect(trustedHtml(keyboard)).toBe(keyboard);
    expect(trustedHtml(keyboard)).toBe(keyboard);

    // Only the last 64 are kept.
    const before = parses();
    for (let index = 0; index < 64; index += 1) catchAll.createHTML!(`<i>${index}</i>`);
    expect(parses()).toBe(before + 64);
    catchAll.createHTML!(keyboard);
    expect(parses()).toBe(before + 65);
  });

  it('the catch-all never lets text become code', async () => {
    const { installTrustedTypes } = await load();
    installTrustedTypes();
    expect(() => trustedTypes.created.get('default')!.createScript!('1')).toThrow(TypeError);
  });

  it.each([
    ['/sw.js'],
    ['/assets/x-123.js'],
    [`${ORIGIN}/sw.js`],
    [`${ORIGIN}/assets/x-123.js`],
    [new URL('/assets/worker-abc.js', ORIGIN)],
  ])('a script address on this origin is accepted: %s', async (address) => {
    const { installTrustedTypes, trustedScriptUrl } = await load();
    installTrustedTypes();
    expect(trustedScriptUrl(address)).toBe(String(address));
  });

  it.each([
    ['https://evil.test/assets/x.js'],
    ['//evil.test/assets/x.js'],
    ['/other.js'],
    ['/assets/../other.js'],
    ['/sw.js/extra.js'],
    ['data:text/javascript,1'],
    [`blob:${ORIGIN}/3b1f`],
    ['javascript:1'],
  ])('any other script address is refused: %s', async (address) => {
    const { installTrustedTypes, trustedScriptUrl } = await load();
    installTrustedTypes();
    expect(() => trustedScriptUrl(address)).toThrow(/unsafe script address/u);
    expect(() => trustedTypes.created.get('default')!.createScriptURL!(address)).toThrow(/unsafe script address/u);
  });

  it("the development server's own paths are accepted while developing", async () => {
    const { installTrustedTypes, trustedScriptUrl } = await load();
    installTrustedTypes();
    expect(import.meta.env.DEV).toBe(true);
    expect(trustedScriptUrl('/src/lib/new-equation/engine.worker.ts?worker_file&type=module')).toContain('/src/');
  });

  it('the inert parse goes through its own policy and runs nothing', async () => {
    const { installTrustedTypes, parseInert } = await load();
    installTrustedTypes();
    const fragment = parseInert('<p>a</p><img src=x onerror="window.__pwned = 1">');
    expect(fragment.querySelector('p')?.textContent).toBe('a');
    expect(fragment.ownerDocument).not.toBe(document);
    expect(trustedTypes.used.at(-1)).toEqual(['rezanova-inert', '<p>a</p><img src=x onerror="window.__pwned = 1">']);
    expect((window as unknown as { __pwned?: number }).__pwned).toBeUndefined();
  });

  it('a second copy of the module on the same page does not throw; the first copy still guards', async () => {
    const first = await load();
    first.installTrustedTypes();
    vi.resetModules();
    const second = await load();
    expect(() => second.installTrustedTypes()).not.toThrow();
    expect(second.trustedHtml('<b>x</b>')).toBe('<b>x</b>');
    expect(second.trustedScriptUrl('/sw.js')).toBe('/sw.js');
    // The second copy has no policy of its own, so a foreign address is still refused by its own rule.
    expect(() => second.trustedScriptUrl('https://evil.test/a.js')).toThrow(/unsafe script address/u);
    expect(trustedTypes.created.size).toBe(4);
  });
});

describe('outside a browser (a unit test, a build tool)', () => {
  beforeEach(() => vi.resetModules());
  afterEach(() => vi.unstubAllGlobals());

  it('an address is handed back as it is: there is no page for a script to load into', async () => {
    vi.stubGlobal('trustedTypes', undefined);
    vi.stubGlobal('location', undefined);
    const { trustedScriptUrl } = await load();
    expect(trustedScriptUrl('/sw.js')).toBe('/sw.js');
  });
});

describe('on a page with a scheme of its own (the desktop app: tauri://localhost)', () => {
  beforeEach(() => {
    vi.resetModules();
    vi.stubGlobal('trustedTypes', undefined);
    // Such a page's `origin` is the string "null", and so is every other address's on that scheme.
    vi.stubGlobal('location', { href: 'tauri://localhost/' });
  });
  afterEach(() => vi.unstubAllGlobals());

  it('accepts its own files and refuses the same path on another host', async () => {
    const { trustedScriptUrl } = await load();
    expect(trustedScriptUrl('/assets/engine.worker-abc.js')).toBe('/assets/engine.worker-abc.js');
    expect(trustedScriptUrl('tauri://localhost/assets/a.js')).toBe('tauri://localhost/assets/a.js');
    expect(() => trustedScriptUrl('tauri://evil/assets/a.js')).toThrow(/unsafe script address/u);
    expect(() => trustedScriptUrl('//evil/assets/a.js')).toThrow(/unsafe script address/u);
    expect(() => trustedScriptUrl('data:text/javascript,1')).toThrow(/unsafe script address/u);
  });
});

describe('on a page with no host at all (a file opened from disk)', () => {
  beforeEach(() => {
    vi.resetModules();
    vi.stubGlobal('trustedTypes', undefined);
    vi.stubGlobal('location', { href: 'file:///opt/app/index.html' });
  });
  afterEach(() => vi.unstubAllGlobals());

  it('refuses another scheme whose address only looks like one of our paths', async () => {
    const { trustedScriptUrl } = await load();
    // Same "null" origin, same empty host, and a path under /assets/: only the scheme tells them apart.
    expect(() => trustedScriptUrl('data:/assets/a.js,1')).toThrow(/unsafe script address/u);
    expect(trustedScriptUrl('/assets/a.js')).toBe('/assets/a.js');
  });
});

describe('in a browser without Trusted Types', () => {
  beforeEach(() => {
    vi.resetModules();
    vi.stubGlobal('trustedTypes', undefined);
  });
  afterEach(() => vi.unstubAllGlobals());

  it('everything returns plain strings and nothing throws', async () => {
    const { installTrustedTypes, parseInert, trustedHtml, trustedScriptUrl } = await load();
    expect(() => installTrustedTypes()).not.toThrow();
    expect(trustedHtml('<span>x</span>')).toBe('<span>x</span>');
    expect(trustedScriptUrl('/sw.js')).toBe('/sw.js');
    expect(trustedScriptUrl(new URL('/assets/a.js', ORIGIN))).toBe(`${ORIGIN}/assets/a.js`);
    expect(parseInert('<p>a</p>').querySelector('p')?.textContent).toBe('a');
  });
});
