#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  auditClipboardCapabilitySetup,
  formatClipboardCapabilityAudit,
} from './clipboard-capability-audit-core.mjs';

const report = auditClipboardCapabilitySetup();
process.stdout.write(`${formatClipboardCapabilityAudit(report)}\n`);
if (!report.ok) process.exitCode = 1;
