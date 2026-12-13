// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateAreaStudies } from './area-studies-core.mjs';

const validatedCount = validateAreaStudies();
console.log(`Area-study templates and committed studies are valid (${validatedCount} file(s)).`);
