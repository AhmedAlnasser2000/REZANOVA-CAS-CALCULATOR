// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.1): the page's Trusted Types policies.
 * With the header's `require-trusted-types-for 'script'`, a string becomes HTML or a script address only
 * through one of these, so text from storage, an import, the clipboard or a dependency cannot become running
 * code at the browser's own API.
 *
 * | Policy                | For                                         | On something unsafe |
 * |-----------------------|---------------------------------------------|---------------------|
 * | `rezanova-html`       | our math renderer, MathLive's own hook      | refuses (throws)    |
 * | `rezanova-script-url` | a worker's or the service worker's address  | refuses (throws)    |
 * | `default`             | strings libraries write (the catch-all)     | removes it          |
 * | `rezanova-inert`      | the guard's own parse; never the live page  | passes through      |
 *
 * The catch-all goes when the native editor replaces MathLive (Equation roadmap, E3). In a browser without
 * Trusted Types nothing is created and the app runs as before.
 */
import { cleaned, unsafeIn } from './html-guard';

type Policy = {
  createHTML(text: string): unknown;
  createScriptURL(text: string): unknown;
};
type PolicyRules = {
  createHTML?: (text: string) => string;
  createScript?: (text: string) => string;
  createScriptURL?: (text: string) => string;
};
type PolicyFactory = { createPolicy(name: string, rules: PolicyRules): Policy };

/** The development server serves workers from its source tree; a built app has only `/assets/` and `/sw.js`. */
const DEVELOPMENT_PATHS = import.meta.env.DEV ? ['/src/', '/@', '/node_modules/'] : [];

/**
 * MathLive rebuilds its keyboard from the same 40,000 characters again and again, and judging them takes about
 * 3 ms a time (measured: 548 ms for 200). The last verdicts are kept, so a repeated write costs a lookup.
 */
const REMEMBERED = 64;

/** `judge(text)`, or what it returned for this same text among the last 64. */
function remembered(verdicts: Map<string, string>, text: string, judge: (text: string) => string): string {
  const known = verdicts.get(text);
  if (known !== undefined) return known;
  const verdict = judge(text);
  if (verdicts.size >= REMEMBERED) verdicts.delete(verdicts.keys().next().value as string);
  verdicts.set(text, verdict);
  return verdict;
}

let asked = false;
let html: Policy | null = null;
let scriptUrl: Policy | null = null;
let inert: Policy | null = null;
let inertDocument: Document | null = null;

/**
 * A script address is ours only on this page's own scheme and host (with its port), as `/sw.js` or under
 * `/assets/`. Returns it unchanged, or throws. Scheme and host are compared themselves, not through `origin`:
 * on a scheme of the app's own (the desktop app's `tauri://localhost`) every address's origin is the same
 * string, "null".
 */
function ownScriptAddress(address: string): string {
  // Outside a browser (a unit test, a build tool) there is no page for a script to load into.
  if (!globalThis.location) return address;
  const here = new URL(globalThis.location.href);
  let url: URL | null = null;
  try {
    url = new URL(address, here);
  } catch {
    url = null;
  }
  const ours = url !== null
    && url.protocol === here.protocol
    && url.host === here.host
    && (url.pathname === '/sw.js'
      || url.pathname.startsWith('/assets/')
      || DEVELOPMENT_PATHS.some((prefix) => url.pathname.startsWith(prefix)));
  if (!ours) throw new TypeError(`unsafe script address: ${address}`);
  return address;
}

/**
 * Parses HTML where it cannot run or load anything: a template in a document that has no window.
 * The guard walks the result; the math clipboard reader reads formulas out of it.
 */
export function parseInert(text: string): DocumentFragment {
  inertDocument ??= document.implementation.createHTMLDocument('');
  const template = inertDocument.createElement('template');
  template.innerHTML = (inert ? inert.createHTML(text) : text) as string;
  return template.content;
}

/** Creates the four policies, once. Safe to call again, and where the browser has no Trusted Types. */
export function installTrustedTypes(): void {
  if (asked) return;
  asked = true;
  const factory = (globalThis as { trustedTypes?: PolicyFactory }).trustedTypes;
  if (!factory) return;
  try {
    inert = factory.createPolicy('rezanova-inert', { createHTML: (text) => text });
    // Only safe strings are remembered here: an unsafe one throws every time.
    const ownVerdicts = new Map<string, string>();
    html = factory.createPolicy('rezanova-html', {
      createHTML: (text) => remembered(ownVerdicts, text, () => {
        const found = unsafeIn(parseInert(text));
        if (found.length > 0) throw new TypeError(`unsafe HTML: ${found[0]}`);
        return text;
      }),
    });
    scriptUrl = factory.createPolicy('rezanova-script-url', { createScriptURL: ownScriptAddress });
    const catchAllVerdicts = new Map<string, string>();
    factory.createPolicy('default', {
      createHTML: (text) => remembered(catchAllVerdicts, text, () => {
        const fragment = parseInert(text);
        return unsafeIn(fragment).length === 0 ? text : cleaned(fragment);
      }),
      createScript: () => {
        throw new TypeError('text may not become code');
      },
      createScriptURL: ownScriptAddress,
    });
  } catch {
    // A name can be created once a page. If another copy of this module got there first, its policies
    // still guard every write (its catch-all sees the plain strings this copy hands on), so this copy
    // keeps none of its own.
    html = null;
    scriptUrl = null;
    inert = null;
  }
}

/** HTML our own code made, for `dangerouslySetInnerHTML` or MathLive's `createHTML`. Throws when it is unsafe. */
export function trustedHtml(text: string): string {
  return (html ? html.createHTML(text) : text) as string;
}

/** The address of one of our own workers or of the service worker. Throws for anything else. */
export function trustedScriptUrl(address: string | URL): string {
  const text = String(address);
  return (scriptUrl ? scriptUrl.createScriptURL(text) : ownScriptAddress(text)) as string;
}
