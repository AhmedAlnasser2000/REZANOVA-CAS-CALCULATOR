// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';
import { websiteUrl } from './scripts/launch.mjs';

export default defineConfig({
  site: websiteUrl,
  output: 'static',
  trailingSlash: 'always',
  integrations: websiteUrl ? [sitemap({ filter: (url) => /^\/(en|ar)\//.test(new URL(url).pathname) })] : [],
  devToolbar: { enabled: false },
  server: { host: true, port: 4173 },
  vite: { server: { allowedHosts: ['terminal.local'], strictPort: true } },
});
