// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { loadEnv } from 'vite';

const env = {
  ...loadEnv('production', process.cwd(), 'PUBLIC_'),
  ...process.env,
};

// Only the official production build may generate indexable pages.
export const websiteUrl = env.PUBLIC_WEBSITE_URL || undefined;
if (websiteUrl) {
  if (new URL(websiteUrl).href !== 'https://www.rezanova-cas.com/')
    throw new Error('Use https://www.rezanova-cas.com/ for production or omit PUBLIC_WEBSITE_URL for previews.');
  const app = new URL(env.PUBLIC_CALCULATOR_URL || 'https://rezanova-cas.com/');
  if (app.href !== 'https://rezanova-cas.com/' || env.PUBLIC_CALCULATOR_READY === 'false')
    throw new Error('Production must link to the live calculator at https://rezanova-cas.com/.');
}
