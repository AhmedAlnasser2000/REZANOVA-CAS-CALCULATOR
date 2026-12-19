// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TRUSTED-TYPES1 (spec §4.1): the first import of `src/main.tsx`. The policies must exist before any other
 * script writes HTML, and a policy name can be created only once a page, so this runs once, at import.
 */
import './zod-jitless';
import { installTrustedTypes } from './trusted-types';

installTrustedTypes();
