// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TRUSTED-TYPES1 (spec §4.1, §4.2): the first import of `src/main.tsx`. The policies must exist before any other
 * script writes HTML, and a policy name can be created only once a page, so this runs once, at import. The
 * built-in object every object inherits from is frozen here too, on the web and in the desktop app.
 */
import './zod-jitless';
import { freezeObjectPrototype } from './freeze-prototype';
import { installTrustedTypes } from './trusted-types';

freezeObjectPrototype();
installTrustedTypes();
