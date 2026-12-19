// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TRUSTED-TYPES1 (spec §4.1): zod probes for `new Function` once to decide whether it may compile its
 * parsers. The policy refuses all text-to-code, so the probe can only fail and leave a report behind.
 * Its documented `jitless` setting turns the probe off; zod then parses without compiling, as it already
 * did under the web app's policy.
 */
import { z } from 'zod';

z.config({ jitless: true });
