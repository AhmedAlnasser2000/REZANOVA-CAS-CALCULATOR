// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT1 G5 parity records for the rational corpus (tools/integration-port/corpus.json); see referee.ts. From the
// repository root:
//   node_modules/.bin/vite-node tools/integration-port/records.ts crates/rezanova-integration/tests/vectors/records.tsv [measurements.json]
import { writeRecords } from './referee';

const [out, measurementsOut] = process.argv.slice(2);
if (!out) throw new Error('usage: records.ts <records.tsv> [measurements.json]');
writeRecords('./corpus.json', out, measurementsOut);
