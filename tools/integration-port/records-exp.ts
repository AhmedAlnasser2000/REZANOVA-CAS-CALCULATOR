// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT2 G5 parity records for the exponential corpus (tools/integration-port/corpus-exponential.json); see referee.ts.
// From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/records-exp.ts crates/rezanova-integration/tests/vectors/records-exp.tsv [measurements.json]
import { writeRecords } from './referee';

const [out, measurementsOut] = process.argv.slice(2);
if (!out) throw new Error('usage: records-exp.ts <records-exp.tsv> [measurements.json]');
writeRecords('./corpus-exponential.json', out, measurementsOut);
