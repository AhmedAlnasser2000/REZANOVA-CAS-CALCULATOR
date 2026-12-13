#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { validateRepoCodexAgentWorkflow } from './codex-agent-workflow-core.mjs';

const result = validateRepoCodexAgentWorkflow();
console.log('Codex controlled-agent workflow');
console.log(`Roles: ${result.roleCount}`);
console.log(`Writable roles: ${result.writableCount}`);
console.log(`Maximum concurrent subagents: ${result.concurrency}`);
