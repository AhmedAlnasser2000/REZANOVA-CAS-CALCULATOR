// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateRepoCiGateAlignment } from './ci-gate-alignment-core.mjs';

const result = validateRepoCiGateAlignment();

console.log(`CI gate alignment is valid (${result.staticGateCount} static gates plus workspace canaries).`);
