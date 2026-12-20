// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// REZANOVA's service worker (OFFLINE1, docs/architecture/app-shell/offline1-spec.md §3). tools/build-service-worker.mjs
// fills the placeholders after every build and writes dist/sw.js. It caches one complete version of the app and
// answers from it, so the app opens without a network once a version is cached.
'use strict';

const VERSION = __VERSION__;
const COMMON = __COMMON__;
const PLAIN = __PLAIN__;
const SIMD = __SIMD__;
const SIMD_PROBE = new Uint8Array(__SIMD_PROBE__);
// Each file's SHA-256 (base64), by URL: what this version's files must be (spec §12).
const HASHES = __HASHES__;
const PREFIX = 'rezanova-';
const CACHE = PREFIX + VERSION;

/** The files this browser needs: the common ones and one WebAssembly build, chosen as the loader chooses it. */
function filesForThisBrowser() {
  let simd = false;
  try {
    simd = WebAssembly.validate(SIMD_PROBE);
  } catch {
    simd = false;
  }
  return COMMON.concat(simd ? SIMD : PLAIN);
}

/** A response safe to store and to answer navigations with (a redirected response cannot answer a navigation). */
async function storable(response) {
  if (!response.redirected) return response;
  return new Response(await response.blob(), { status: response.status, statusText: response.statusText, headers: response.headers });
}

/** Throws unless the response's bytes are this version's: a corrupted, altered or other-version file is never cached. */
async function verify(url, response) {
  const expected = HASHES[url];
  if (typeof expected !== 'string') throw new Error(`${url}: not one of this version's files`);
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', await response.clone().arrayBuffer()));
  let binary = '';
  for (const byte of digest) binary += String.fromCharCode(byte);
  if (btoa(binary) !== expected) throw new Error(`${url}: its bytes are not this version's`);
}

// Install: every file or none, and each one verified. One failure deletes this version's cache, so the previous
// version stays in use.
self.addEventListener('install', event => {
  event.waitUntil((async () => {
    const files = filesForThisBrowser();
    const cache = await caches.open(CACHE);
    try {
      const responses = await Promise.all(files.map(async url => {
        const response = await fetch(url, { cache: 'reload', credentials: 'same-origin' });
        if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
        await verify(url, response);
        return [url, await storable(response)];
      }));
      await Promise.all(responses.map(([url, response]) => cache.put(url, response)));
    } catch (error) {
      await caches.delete(CACHE);
      throw error;
    }
  })());
});

// Activate: this version and the one before it are kept, older ones go. A page still open on the previous version
// (another tab when this one reloaded) can then still load the parts it has not opened yet. This worker then controls
// the open pages of the same origin.
const META = PREFIX + 'meta';
const VERSIONS_KEY = '/__rezanova_versions__';
self.addEventListener('activate', event => {
  event.waitUntil((async () => {
    const meta = await caches.open(META);
    const stored = await meta.match(VERSIONS_KEY);
    const previous = stored ? await stored.json() : [];
    const kept = previous.filter(version => version !== VERSION).slice(-1).concat([VERSION]);
    await meta.put(VERSIONS_KEY, new Response(JSON.stringify(kept), { headers: { 'content-type': 'application/json' } }));
    const keep = new Set(kept.map(version => PREFIX + version).concat([META]));
    const names = await caches.keys();
    await Promise.all(names.filter(name => name.startsWith(PREFIX) && !keep.has(name)).map(name => caches.delete(name)));
    await self.clients.claim();
  })());
});

// A waiting version takes over only when the page asks (the "Update ready — Reload" notice), never by itself.
self.addEventListener('message', event => {
  const data = event.data;
  if (!data || typeof data !== 'object') return;
  if (data.type === 'rezanova:activate') self.skipWaiting();
  if (data.type === 'rezanova:version' && event.ports && event.ports[0]) event.ports[0].postMessage({ version: VERSION });
});

// Fetch: navigations get the cached page; cached files come from the cache; anything else goes to the network.
self.addEventListener('fetch', event => {
  const request = event.request;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  // A direct visit to a crawler document must reach the host, even from an installed app.
  if (['/robots.txt', '/sitemap.xml', '/llms.txt'].includes(url.pathname)) return;
  const key = request.mode === 'navigate' ? '/' : url.pathname;
  event.respondWith((async () => {
    const cache = await caches.open(CACHE);
    // The page is always this version's; another file may be the previous version's, for a page still open on it.
    const cached = (await cache.match(key)) || (request.mode === 'navigate' ? undefined : await caches.match(key));
    return cached || fetch(request);
  })());
});
