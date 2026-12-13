// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateMathfieldPlaceholders } from './mathfield-placeholders-core.mjs';

const result = validateMathfieldPlaceholders();
console.log(`Math-field placeholders follow the policy (${result.files} source file(s)).`);
