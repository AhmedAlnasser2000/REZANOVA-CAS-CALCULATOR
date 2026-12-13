// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateSourceMirrors } from './source-mirrors-core.mjs';

const registry = validateSourceMirrors();

console.log(`Source mirror registry is valid (${registry.length} mirror(s)).`);
