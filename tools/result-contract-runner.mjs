#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { runResultContractCommand } from './result-contract-runner-core.mjs';

process.exitCode = await runResultContractCommand({
  callerArgs: process.argv.slice(2),
});
