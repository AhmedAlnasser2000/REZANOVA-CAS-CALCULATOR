// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateCompartmentBoundaries } from './compartment-boundaries-core.mjs';

const result = validateCompartmentBoundaries();
console.log(
  `Compartment boundaries are valid (${result.sourceFiles} source file(s), OOE: ${result.ooe.tsFiles} TypeScript / ${result.ooe.rustFiles} Rust file(s)).`,
);
