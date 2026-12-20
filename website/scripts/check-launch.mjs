// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { websiteUrl } from './launch.mjs';

if (!websiteUrl) throw new Error('Set PUBLIC_WEBSITE_URL=https://www.rezanova-cas.com/ before publishing.');
console.log('Production origins verified. Check both sites after deployment.');
