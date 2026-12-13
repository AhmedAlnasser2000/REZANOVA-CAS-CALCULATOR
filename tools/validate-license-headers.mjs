// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateLicenseHeaders } from './license-headers-core.mjs';

try {
  const result = validateLicenseHeaders();
  console.log(
    `License headers are valid (${result.checked} code file(s), ${result.thirdParty} third-party file(s) allowed).`,
  );
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
}
