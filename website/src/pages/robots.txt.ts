// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { APIRoute } from 'astro';

// Let crawlers see the noindex tag on previews. Production advertises only its own sitemap.
export const GET: APIRoute = ({ site }) => {
  const sitemap = site ? '\nSitemap: ' + new URL('/sitemap-index.xml', site).href + '\n' : '';
  return new Response('User-agent: *\nAllow: /\n' + sitemap, {
    headers: { 'Content-Type': 'text/plain; charset=utf-8' },
  });
};
