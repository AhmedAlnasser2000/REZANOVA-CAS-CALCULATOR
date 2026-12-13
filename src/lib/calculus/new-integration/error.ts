// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { buildCanonicalResultDocument } from '../../result-contract/current';
export function integrationError(message: string, title = 'Integration could not complete') {
  return buildCanonicalResultDocument({outcomeKind: 'error', title, error: message, warnings: []});
}
